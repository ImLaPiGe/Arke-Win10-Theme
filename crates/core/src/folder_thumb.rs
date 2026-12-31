// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! A folder's preview drawn on Windows' own folder icon (this fork): the folder icon with its
//! first one or two pictures as sheets tucked into it, as File Explorer draws a folder's
//! thumbnail on Windows 10. The layout was measured on Windows' own folder thumbnails, on a
//! 256 px canvas.
//!
//! Each picture fills its sheet (stretched, as Explorer draws them), the second sheet lies in
//! front of the first toward the left, and the folder icon's front cover is drawn back over
//! their left edge so they look tucked into the folder. Pure CPU, no allocations but the output:
//! the folder icon is the base and one 2×2-supersampled pass fills every pixel.

#![expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "pixel coordinates and colors: small values, clamped before they are cast"
)]

use crate::thumbs::Thumbnail;

/// The square the layout is measured on: every coordinate below is in this canvas.
const CANVAS: f32 = 256.;

/// A picture's sheet on the canvas: the inverse perspective mapping from a canvas point to the
/// picture's normalized `(u, v)` (0..=1 each way), and the bounding box for quick rejection.
struct Sheet {
    inv: [[f32; 3]; 3],
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

/// The first picture's sheet (the only one for a single picture): wide, behind on the right.
/// Its quad is (77.5, 39), (205.5, 57), (205.5, 233), (77.5, 215).
const SHEET_A: Sheet = Sheet {
    inv: [
        [0.00781250, 0.0, -0.60546875],
        [-0.00079901, 0.00568182, -0.15966797],
        [0.0, 0.0, 1.0],
    ],
    left: 77.5,
    right: 205.5,
    top: 39.0,
    bottom: 233.0,
};

/// The second picture's sheet: narrower, in front toward the left, tilted more.
/// Its quad is (60.7, 39.9), (159, 78), (159, 247), (60.7, 213.4).
const SHEET_B: Sheet = Sheet {
    inv: [
        [0.00975289, 0.0, -0.59200032],
        [-0.00219873, 0.00567283, -0.09288328],
        [-0.00025969, 0.0, 1.0],
    ],
    left: 60.7,
    right: 159.0,
    top: 39.9,
    bottom: 247.0,
};

impl Sheet {
    /// The picture's `(u, v)` under canvas point `(x, y)`, if the point lies on the sheet.
    #[inline]
    fn at(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let m = &self.inv;
        let w = m[2][0] * x + m[2][1] * y + m[2][2];
        if w <= 0. {
            return None;
        }
        let u = (m[0][0] * x + m[0][1] * y + m[0][2]) / w;
        let v = (m[1][0] * x + m[1][1] * y + m[1][2]) / w;
        ((0. ..=1.).contains(&u) && (0. ..=1.).contains(&v)).then_some((u, v))
    }
}

/// The right edge (canvas x) of the folder icon's front cover at canvas `y`: left of it the
/// cover is drawn over the sheets. Measured on Windows 10's yellow folder icon at 256 px.
fn cover_edge(y: f32) -> f32 {
    if y < 40. {
        59.5
    } else if y < 177. {
        (59.5 + 1.25 * (y - 40.)).min(93.)
    } else if y < 188. {
        93. - (y - 177.) * (4. / 11.)
    } else {
        89.
    }
}

/// One pixel of `img` as premultiplied RGBA, 0..=255.
#[inline]
fn texel(img: &Thumbnail, x: usize, y: usize) -> [f32; 4] {
    let at = (y * img.width as usize + x) * 4;
    let p = &img.rgba[at..at + 4];
    let a = f32::from(p[3]);
    [
        f32::from(p[0]) * a / 255.,
        f32::from(p[1]) * a / 255.,
        f32::from(p[2]) * a / 255.,
        a,
    ]
}

/// Bilinear sample of `img` at `(fx, fy)` in pixels (clamped to its edges), premultiplied RGBA.
#[inline]
fn sample(img: &Thumbnail, fx: f32, fy: f32) -> [f32; 4] {
    let max_x = img.width.saturating_sub(1) as f32;
    let max_y = img.height.saturating_sub(1) as f32;
    let fx = fx.clamp(0., max_x);
    let fy = fy.clamp(0., max_y);
    let x0 = fx as usize;
    let y0 = fy as usize;
    let x1 = (x0 + 1).min(img.width as usize - 1);
    let y1 = (y0 + 1).min(img.height as usize - 1);
    let tx = fx - x0 as f32;
    let ty = fy - y0 as f32;
    let (c00, c10) = (texel(img, x0, y0), texel(img, x1, y0));
    let (c01, c11) = (texel(img, x0, y1), texel(img, x1, y1));
    let mut out = [0f32; 4];
    for (i, out) in out.iter_mut().enumerate() {
        let top = c00[i] + (c10[i] - c00[i]) * tx;
        let bottom = c01[i] + (c11[i] - c01[i]) * tx;
        *out = top + (bottom - top) * ty;
    }
    out
}

/// A premultiplied color as a straight RGBA byte pixel.
#[inline]
fn straight(p: [f32; 4]) -> [u8; 4] {
    let a = p[3];
    let scale = if a > 0. { 255. / a } else { 0. };
    [
        (p[0] * scale).round().clamp(0., 255.) as u8,
        (p[1] * scale).round().clamp(0., 255.) as u8,
        (p[2] * scale).round().clamp(0., 255.) as u8,
        a.round().clamp(0., 255.) as u8,
    ]
}

/// `folder` (the system's own folder icon) with `photos` (one or two; the second in front) drawn
/// on its sheets, its front cover drawn back over their left edge: `side` pixels each way.
/// `None` for no picture, an unusable one, or a side outside 16..=4096.
pub fn compose_on_folder(folder: &Thumbnail, photos: &[Thumbnail], side: u32) -> Option<Thumbnail> {
    let photos = &photos[..photos.len().min(2)];
    if !(16..=4096).contains(&side) || photos.is_empty() {
        return None;
    }
    let usable = |t: &Thumbnail| {
        t.width > 0
            && t.height > 0
            && u64::from(t.width)
                .checked_mul(u64::from(t.height))
                .and_then(|pixels| pixels.checked_mul(4))
                .is_some_and(|need| need == t.rgba.len() as u64)
    };
    if !usable(folder) || !photos.iter().all(usable) {
        return None;
    }
    let size = side as usize;
    let step = CANVAS / side as f32;
    let exact = folder.width == side && folder.height == side;
    // The second picture's sheet is in front of the first's.
    let second = (photos.len() > 1).then(|| (&SHEET_B, &photos[1]));
    let first = (&SHEET_A, &photos[0]);
    // The quick-reject box covers both sheets: the front sheet sticks out to the left of the
    // back one, so SHEET_A's left edge alone would skip the second sheet's top-left corner.
    let sheets_left = SHEET_A.left.min(SHEET_B.left);
    let sheets_right = SHEET_A.right.max(SHEET_B.right);
    let sheets_top = SHEET_A.top.min(SHEET_B.top);
    let sheets_bottom = SHEET_A.bottom.max(SHEET_B.bottom);
    let (fw, fh) = (folder.width as f32, folder.height as f32);
    let mut out = vec![0u8; size * size * 4];
    for y in 0..size {
        let cy0 = y as f32 * step;
        let cy1 = cy0 + step;
        // The most the cover reaches over this row: whole pixels left of it are the icon as is.
        let covered = cover_edge(cy0).min(cover_edge(cy1));
        let y_line = y * size * 4;
        for x in 0..size {
            let cx0 = x as f32 * step;
            let cx1 = cx0 + step;
            let at = y_line + x * 4;
            // Whole pixel under the front cover, or clear of every sheet: the icon as it is.
            if cx1 <= covered
                || cx1 <= sheets_left
                || cx0 >= sheets_right
                || cy1 <= sheets_top
                || cy0 >= sheets_bottom
            {
                let p = if exact {
                    let s = (y * size + x) * 4;
                    premul_of(&folder.rgba[s..s + 4])
                } else {
                    sample(
                        folder,
                        (x as f32 + 0.5) * fw / side as f32 - 0.5,
                        (y as f32 + 0.5) * fh / side as f32 - 0.5,
                    )
                };
                out[at..at + 4].copy_from_slice(&straight(p));
                continue;
            }
            let base = if exact {
                let s = (y * size + x) * 4;
                premul_of(&folder.rgba[s..s + 4])
            } else {
                sample(
                    folder,
                    (x as f32 + 0.5) * fw / side as f32 - 0.5,
                    (y as f32 + 0.5) * fh / side as f32 - 0.5,
                )
            };
            // 2×2 subsamples for smooth sheet and cover edges.
            let mut sum = [0f32; 4];
            for (ox, oy) in [(0.25f32, 0.25f32), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let cx = cx0 + ox * step;
                let cy = cy0 + oy * step;
                if cx <= cover_edge(cy) {
                    for (s, b) in sum.iter_mut().zip(base) {
                        *s += b;
                    }
                    continue;
                }
                let hit = second
                    .and_then(|(sheet, photo)| sheet.at(cx, cy).map(|uv| (photo, uv)))
                    .or_else(|| first.0.at(cx, cy).map(|uv| (first.1, uv)));
                if let Some((photo, (u, v))) = hit {
                    let c = sample(
                        photo,
                        u * photo.width as f32 - 0.5,
                        v * photo.height as f32 - 0.5,
                    );
                    let keep = 1. - c[3] / 255.;
                    for i in 0..3 {
                        sum[i] += c[i] + base[i] * keep;
                    }
                    sum[3] += c[3] + base[3] * keep;
                } else {
                    for (s, b) in sum.iter_mut().zip(base) {
                        *s += b;
                    }
                }
            }
            for s in &mut sum {
                *s *= 0.25;
            }
            out[at..at + 4].copy_from_slice(&straight(sum));
        }
    }
    Some(Thumbnail {
        width: side,
        height: side,
        rgba: out,
    })
}

/// `icon` cut down to the box its pixels fill: a file type's icon drawn as a sheet fills it,
/// as Windows draws the icon of a file that has no thumbnail on a folder's preview. An icon
/// with nothing drawn comes back as it is.
pub fn trimmed(icon: &Thumbnail) -> Thumbnail {
    let whole = |x: u32, y: u32, w: u32, h: u32| Thumbnail {
        width: w,
        height: h,
        rgba: {
            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for row in y..y + h {
                let start = ((row * icon.width + x) * 4) as usize;
                rgba.extend_from_slice(&icon.rgba[start..start + (w * 4) as usize]);
            }
            rgba
        },
    };
    let Some((x, y, w, h)) = icon.content_box() else {
        return icon.clone();
    };
    if x == 0 && y == 0 && w == icon.width && h == icon.height {
        return icon.clone();
    }
    whole(x, y, w, h)
}

/// One straight RGBA pixel as premultiplied RGBA, 0..=255.
#[inline]
fn premul_of(p: &[u8]) -> [f32; 4] {
    let a = f32::from(p[3]);
    [
        f32::from(p[0]) * a / 255.,
        f32::from(p[1]) * a / 255.,
        f32::from(p[2]) * a / 255.,
        a,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, [r, g, b, a]: [u8; 4]) -> Thumbnail {
        let rgba = [r, g, b, a]
            .into_iter()
            .cycle()
            .take((width * height * 4) as usize)
            .collect();
        Thumbnail {
            width,
            height,
            rgba,
        }
    }

    fn pixel(img: &Thumbnail, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * img.width + x) * 4) as usize;
        let p = &img.rgba[at..at + 4];
        [p[0], p[1], p[2], p[3]]
    }

    const FOLDER: [u8; 4] = [240, 200, 100, 255];
    const RED: [u8; 4] = [220, 30, 30, 255];
    const GREEN: [u8; 4] = [30, 170, 60, 255];

    #[test]
    fn each_picture_lies_on_its_sheet_and_the_cover_stays_in_front() {
        let folder = solid(256, 256, FOLDER);
        let one = compose_on_folder(&folder, &[solid(32, 32, RED)], 256).expect("drawn");
        assert_eq!((one.width, one.height), (256, 256));
        // Right of the cover and on the first sheet: the picture.
        assert_eq!(pixel(&one, 180, 120), RED);
        // Under the cover's right side: the folder icon as it is, never the picture.
        assert_eq!(pixel(&one, 60, 100), FOLDER);
        assert_eq!(pixel(&one, 85, 150), FOLDER);
        // Clear of the sheets (top right corner): the icon.
        assert_eq!(pixel(&one, 235, 20), FOLDER);

        let two = compose_on_folder(
            &folder,
            &[solid(32, 32, RED), solid(32, 32, GREEN)],
            256,
        )
        .expect("drawn");
        // On the second (front, left) sheet: the second picture.
        assert_eq!(pixel(&two, 130, 150), GREEN);
        // Its top-left corner sticks out left of the first sheet's x=77.5: still drawn.
        assert_eq!(pixel(&two, 75, 46), GREEN);
        // On the first sheet, clear of the second: the first picture.
        assert_eq!(pixel(&two, 190, 120), RED);
        // Under the cover: the icon.
        assert_eq!(pixel(&two, 60, 100), FOLDER);
    }

    #[test]
    fn a_types_icon_fills_its_sheet_by_what_it_draws() {
        // A page drawn in the middle of a see-through canvas, as a type's icon is: trimmed to
        // the page, it fills the sheet's quad; its own see-through parts still let the folder
        // through.
        let mut page = solid(64, 64, [0, 0, 0, 0]);
        for y in 8..56 {
            for x in 16..48 {
                let at = ((y * 64 + x) * 4) as usize;
                page.rgba[at..at + 4].copy_from_slice(&[240, 240, 240, 255]);
            }
        }
        let cut = trimmed(&page);
        assert_eq!((cut.width, cut.height), (32, 48));
        let folder = solid(256, 256, FOLDER);
        let icon = compose_on_folder(&folder, &[cut], 256).expect("drawn");
        // Inside the trimmed page near the sheet's top-left corner: the page.
        assert_eq!(pixel(&icon, 82, 48), [240, 240, 240, 255]);
        // Just above that corner, off the sheet: the folder icon.
        assert_eq!(pixel(&icon, 82, 38), FOLDER);

        // A see-through gap inside the page lets the folder icon show through.
        let mut gap = page.clone();
        for y in 24..40 {
            for x in 24..40 {
                let at = ((y * 64 + x) * 4) as usize;
                gap.rgba[at..at + 4].copy_from_slice(&[0, 0, 0, 0]);
            }
        }
        let icon = compose_on_folder(&folder, &[trimmed(&gap)], 256).expect("drawn");
        // Centre of the sheet (canvas ~141, 136) is in the gap: the folder's own colour.
        assert_eq!(pixel(&icon, 141, 136), FOLDER);
        // An icon with nothing drawn is kept as it is.
        let empty = trimmed(&solid(32, 16, [0, 0, 0, 0]));
        assert_eq!((empty.width, empty.height), (32, 16));
    }

    #[test]
    fn small_sides_and_unusable_inputs() {
        let folder = solid(256, 256, FOLDER);
        let photo = solid(64, 64, RED);
        for side in [16, 48, 64, 96] {
            let icon = compose_on_folder(&folder, &[photo.clone()], side).expect("drawn");
            assert_eq!((icon.width, icon.height), (side, side));
            // Mid height, right of the front cover: the picture, at every size.
            let x = side * 3 / 4;
            let y = side * 5 / 8;
            let p = pixel(&icon, x, y);
            assert_eq!(p[3], 255);
            assert!(p[0] > 150 && p[1] < 90, "the picture at {side}px: {p:?}");
        }
        // A folder icon larger than the side is sampled down.
        let big = solid(512, 512, FOLDER);
        let icon = compose_on_folder(&big, &[photo.clone()], 64).expect("drawn");
        assert_eq!(pixel(&icon, 60, 5)[..3], FOLDER[..3]);
        // No picture or too small: none.
        assert!(compose_on_folder(&folder, &[], 64).is_none());
        assert!(compose_on_folder(&folder, &[photo.clone()], 8).is_none());
        assert!(compose_on_folder(&folder, &[photo.clone()], 4097).is_none());
        assert!(compose_on_folder(&solid(0, 0, FOLDER), &[photo.clone()], 64).is_none());
        // Absurd sizes multiply past u64: rejected, never panicking or reading past a buffer.
        let absurd = solid(8, 8, RED);
        let absurd = Thumbnail {
            width: u32::MAX,
            height: u32::MAX,
            ..absurd
        };
        assert!(compose_on_folder(&absurd, &[photo.clone()], 64).is_none());
        assert!(compose_on_folder(&folder, &[absurd], 64).is_none());
    }
}
