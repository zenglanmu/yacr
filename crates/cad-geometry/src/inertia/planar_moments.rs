#![allow(unused_imports, unused_macros)]
use super::*;

/// The signed planar moments of one region about the origin of one 2D frame.
///
/// See the module docs for the sign convention. The second moments are about
/// the **frame origin**, not the centroid; [`Self::centroidal`] shifts them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarMoments {
    /// `∬ dA` (signed by the ring's winding).
    pub area: f64,
    /// `∬ x dA`.
    pub first_x: f64,
    /// `∬ y dA`.
    pub first_y: f64,
    /// `∬ x² dA`.
    pub second_x: f64,
    /// `∬ y² dA`.
    pub second_y: f64,
    /// `∬ xy dA`.
    pub second_xy: f64,
}
impl PlanarMoments {
    /// Every moment zero (the additive identity of [`Self::add`]).
    pub const ZERO: Self = Self {
        area: 0.0,
        first_x: 0.0,
        first_y: 0.0,
        second_x: 0.0,
        second_y: 0.0,
        second_xy: 0.0,
    };

    /// Every moment multiplied by `factor` (a uniform scale, or `-1.0` to flip
    /// the sign convention).
    pub fn scaled(self, factor: f64) -> Self {
        Self {
            area: self.area * factor,
            first_x: self.first_x * factor,
            first_y: self.first_y * factor,
            second_x: self.second_x * factor,
            second_y: self.second_y * factor,
            second_xy: self.second_xy * factor,
        }
    }

    /// The geometric (positive-area) convention: flip every moment when the
    /// signed area came out negative.
    ///
    /// A second moment is a physical magnitude, so a caller that only wants the
    /// geometry (not a hatch's hole subtraction) normalises the winding away
    /// here instead of taking an absolute value per term.
    pub fn with_positive_area(self) -> Self {
        if self.area < 0.0 {
            self.scaled(-1.0)
        } else {
            self
        }
    }

    /// Whether every moment is finite.
    pub fn is_finite(self) -> bool {
        self.area.is_finite()
            && self.first_x.is_finite()
            && self.first_y.is_finite()
            && self.second_x.is_finite()
            && self.second_y.is_finite()
            && self.second_xy.is_finite()
    }

    /// The region's centroid in the frame, or `None` when the area is zero (or
    /// underflowed to nothing, the `AREA OBJECT` zero-area rule).
    pub fn centroid(self) -> Option<[f64; 2]> {
        if !self.area.is_finite() || self.area.abs() < 1e-15 {
            return None;
        }
        let centroid = [self.first_x / self.area, self.first_y / self.area];
        if !centroid[0].is_finite() || !centroid[1].is_finite() {
            return None;
        }
        Some(centroid)
    }

    /// The centroidal inertia tensor, by the parallel-axis theorem:
    /// `Ix = ∬y² dA − A·yc²`, `Iy = ∬x² dA − A·xc²`,
    /// `Ixy = ∬xy dA − A·xc·yc`.
    ///
    /// `None` when the area is zero (see [`Self::centroid`]).
    pub fn centroidal(self) -> Option<PlanarInertia> {
        let centroid = self.centroid()?;
        let area = self.area;
        let [cx, cy] = centroid;
        Some(PlanarInertia {
            area,
            centroid,
            inertia_x: self.second_y - area * cy * cy,
            inertia_y: self.second_x - area * cx * cx,
            product_xy: self.second_xy - area * cx * cy,
        })
    }
}
impl std::ops::Add for PlanarMoments {
    type Output = Self;

    /// Sum two regions' moments measured in the **same** frame. This is how a
    /// hatch's loops (signed by nesting parity) and a multi-region selection are
    /// combined; the frames must already agree (see [`reexpress`]).
    fn add(self, other: Self) -> Self {
        Self {
            area: self.area + other.area,
            first_x: self.first_x + other.first_x,
            first_y: self.first_y + other.first_y,
            second_x: self.second_x + other.second_x,
            second_y: self.second_y + other.second_y,
            second_xy: self.second_xy + other.second_xy,
        }
    }
}
/// A region's centroidal second moments, i.e. its 2D inertia tensor.
///
/// `inertia_x` is the second moment **about** the centroidal axis parallel to
/// the frame's `u` direction (`∬(y−yc)² dA`), `inertia_y` about the axis
/// parallel to `v` (`∬(x−xc)² dA`), and `product_xy` is `∬(x−xc)(y−yc) dA`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarInertia {
    /// The region's signed area (positive after
    /// [`PlanarMoments::with_positive_area`], negative for a hatch hole sum).
    pub area: f64,
    /// The region's centroid, in the frame.
    pub centroid: [f64; 2],
    /// `∬(y−yc)² dA`.
    pub inertia_x: f64,
    /// `∬(x−xc)² dA`.
    pub inertia_y: f64,
    /// `∬(x−xc)(y−yc) dA`.
    pub product_xy: f64,
}
impl PlanarInertia {
    /// The polar second moment `J = Ix + Iy` (the moment about the axis normal
    /// to the plane through the centroid).
    pub fn polar(&self) -> f64 {
        self.inertia_x + self.inertia_y
    }

    /// The radius of gyration about the centroidal `u`-parallel axis:
    /// `kx = sqrt(Ix / A)`.
    pub fn gyration_x(&self) -> Option<f64> {
        self.gyration(self.inertia_x)
    }

    /// The radius of gyration about the centroidal `v`-parallel axis:
    /// `ky = sqrt(Iy / A)`.
    pub fn gyration_y(&self) -> Option<f64> {
        self.gyration(self.inertia_y)
    }

    /// The radius of gyration about the polar axis: `kz = sqrt(J / A)`.
    pub fn gyration_polar(&self) -> Option<f64> {
        self.gyration(self.polar())
    }

    fn gyration(&self, second_moment: f64) -> Option<f64> {
        if !self.area.is_finite() || self.area <= 0.0 || !second_moment.is_finite() {
            return None;
        }
        let value = (second_moment / self.area).sqrt();
        (value.is_finite() && value >= 0.0).then_some(value)
    }

    /// Whether the tensor is a real region's (finite, positive semi-definite).
    ///
    /// A region's second moments always satisfy `Ix >= 0`, `Iy >= 0` and
    /// `Ix·Iy − Ixy² >= 0`; a violation means the accumulated arithmetic went
    /// wrong and the caller must refuse rather than print the numbers.
    pub fn is_finite_and_valid(&self) -> bool {
        let finite = self.area.is_finite()
            && self.centroid[0].is_finite()
            && self.centroid[1].is_finite()
            && self.inertia_x.is_finite()
            && self.inertia_y.is_finite()
            && self.product_xy.is_finite();
        if !finite || self.area < 0.0 || self.inertia_x < 0.0 || self.inertia_y < 0.0 {
            return false;
        }
        let determinant = self.inertia_x * self.inertia_y - self.product_xy * self.product_xy;
        determinant >= -1e-9 * (self.inertia_x * self.inertia_y).abs()
    }

    /// The principal second moments and the axes they are measured about.
    ///
    /// The eigen-decomposition is of the second-moment matrix
    /// `[[Ix, −Ixy], [−Ixy, Iy]]`, whose quadratic form `nᵀMn` is the second
    /// moment about the direction `n`; its eigenvalues are therefore the
    /// extremal second moments and its eigenvectors the axes they belong to.
    /// `major` is the larger of the two and is paired with `major_axis`.
    ///
    /// `None` when a principal value is not finite (see
    /// [`Self::is_finite_and_valid`] for the full validity rule).
    pub fn principal(&self) -> Option<PrincipalAxes> {
        let eigen =
            crate::vector::symmetric_eigen_2x2(self.inertia_x, -self.product_xy, self.inertia_y);
        if !eigen.major.is_finite() || !eigen.minor.is_finite() {
            return None;
        }
        let (ax, ay) = eigen.axis;
        if !ax.is_finite() || !ay.is_finite() {
            return None;
        }
        Some(PrincipalAxes {
            major: eigen.major,
            minor: eigen.minor,
            major_axis: [ax, ay],
            angle: ay.atan2(ax),
        })
    }
}
/// The principal second moments of a [`PlanarInertia`] and their axes.
///
/// Both axes are directions, not orientations: `n` and `−n` describe the same
/// axis. `major >= minor` always holds, and `major + minor == Ix + Iy` (the
/// polar moment is invariant).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrincipalAxes {
    /// The larger principal second moment.
    pub major: f64,
    /// The smaller principal second moment.
    pub minor: f64,
    /// Unit direction, in the frame's `(x, y)` coordinates, of the axis
    /// `major` is measured about.
    pub major_axis: [f64; 2],
    /// `atan2(major_axis[1], major_axis[0])`, in radians.
    pub angle: f64,
}
impl PrincipalAxes {
    /// The other principal axis (a quarter turn from [`Self::major_axis`]).
    pub fn minor_axis(&self) -> [f64; 2] {
        [-self.major_axis[1], self.major_axis[0]]
    }
}
/// The **exact** planar moments of a plain polygon ring (no bulges).
///
/// Closed-form Green's-theorem accumulation over the closed ring `flat` (which
/// must not repeat its first vertex). The second moments are about the frame
/// origin; `flat` may be any winding (see [`PlanarMoments::with_positive_area`]).
pub fn polygon_moments(flat: &[[f64; 2]]) -> PlanarMoments {
    let mut moments = PlanarMoments::ZERO;
    let count = flat.len();
    if count < 3 {
        return moments;
    }
    for index in 0..count {
        let a = flat[index];
        let b = flat[(index + 1) % count];
        let cross = a[0] * b[1] - b[0] * a[1];
        moments.area += 0.5 * cross;
        moments.first_x += (a[0] + b[0]) * cross / 6.0;
        moments.first_y += (a[1] + b[1]) * cross / 6.0;
        moments.second_x += (a[0] * a[0] + a[0] * b[0] + b[0] * b[0]) * cross / 12.0;
        moments.second_y += (a[1] * a[1] + a[1] * b[1] + b[1] * b[1]) * cross / 12.0;
        moments.second_xy +=
            cross * (2.0 * a[0] * a[1] + a[0] * b[1] + b[0] * a[1] + 2.0 * b[0] * b[1]) / 24.0;
    }
    moments
}
/// Below this **signed included angle** (|θ| < 1e-3 rad) the circular-segment
/// area and centroid are evaluated by their series, exactly like
/// [`crate::measure_bulged_ring_area`] does: `θ − sin θ` loses every significant
/// digit to cancellation there while the series stays exact to double precision.
pub(crate) const BULGE_SEGMENT_SERIES_RADIANS: f64 = 1e-3;
/// Below this **half-angle** (`α = |θ|/2 < 1e-2 rad`) the circular segment's
/// centroidal second moments are evaluated by their series.
///
/// The second moments are `O(R⁴α³)` while the closed form subtracts `O(R⁴α)`
/// values, so the cancellation (`~1/α²` in relative terms) becomes visible one
/// order earlier than it does for the area. The branch cuts over well before the
/// exact form's absolute error (`~ε·R⁴/α`) can reach the printing precision, and
/// its own truncation (`O(R⁴α⁹)`) is far below it.
pub(crate) const CAP_SECOND_MOMENT_SERIES_RADIANS: f64 = 1e-2;
