// CS116A Final Project: Gemstones

use glam::Vec3;

/// Mirror reflection: flip the part of d that runs along the normal.
///   r = d - 2 (d . n) n
pub fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}

/// Refraction direction from Snell's law, n1 sin(theta_i) = n2 sin(theta_t)
/// (Marschner & Shirley 13.1). With cos_i = -d . n and eta = n1 / n2:
///   sin^2(theta_t) = eta^2 (1 - cos_i^2)
///   t = eta d + (eta cos_i - cos_t) n
/// Returns None when sin^2(theta_t) > 1: total internal reflection (TIR),
/// all light reflects and no refracted ray exists.
pub fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
    let cos_i = (-d.dot(n)).clamp(-1.0, 1.0);
    let sin2_t = eta * eta * (1.0 - cos_i * cos_i);
    if sin2_t > 1.0 {
        return None; // total internal reflection
    }
    let cos_t = (1.0 - sin2_t).sqrt();
    Some((eta * d + (eta * cos_i - cos_t) * n).normalize())
}

/// Schlick's approximation of the Fresnel reflectance (Schlick 1994):
///   R0 = ((n1 - n2) / (n1 + n2))^2
///   R(theta) = R0 + (1 - R0) (1 - cos theta)^5
/// cos theta is measured on the side of the LESS dense medium (air), so it is
/// the incident angle when entering the stone and the refracted angle when leaving.
pub fn schlick(cos_theta: f32, n1: f32, n2: f32) -> f32 {
    let r0 = ((n1 - n2) / (n1 + n2)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cos_theta.clamp(0.0, 1.0)).powi(5)
}

/// Beer-Lambert law: light that travels a distance d through an absorbing
/// medium keeps the fraction  e^(-sigma d)  of each color channel.
/// sigma is the absorption coefficient per unit length (RGB).
pub fn beer_lambert(sigma: Vec3, distance: f32) -> Vec3 {
    Vec3::new(
        (-sigma.x * distance).exp(),
        (-sigma.y * distance).exp(),
        (-sigma.z * distance).exp(),
    )
}

/// Critical angle for total internal reflection, from inside a medium of index n
/// into air:  theta_c = asin(1 / n).
#[allow(dead_code)]
pub fn critical_angle_deg(n: f32) -> f32 {
    (1.0 / n).asin().to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < EPS
    }

    #[test]
    fn reflect_flips_the_normal_part() {
        // Lecture example: d = (0.6, -0.8, 0) on a floor -> (0.6, 0.8, 0).
        let r = reflect(Vec3::new(0.6, -0.8, 0.0), Vec3::Y);
        assert!(close(r, Vec3::new(0.6, 0.8, 0.0)));
    }

    #[test]
    fn straight_in_does_not_bend() {
        let t = refract(-Vec3::Y, Vec3::Y, 1.0 / 1.5).unwrap();
        assert!(close(t, -Vec3::Y));
    }

    #[test]
    fn snell_law_holds() {
        // 45 degrees from air into glass: sin(theta_t) = sin(45) / 1.5.
        let d = Vec3::new(1.0, -1.0, 0.0).normalize();
        let t = refract(d, Vec3::Y, 1.0 / 1.5).unwrap();
        let sin_t = t.x; // tangent component of a unit vector
        assert!((sin_t - (45f32.to_radians().sin() / 1.5)).abs() < EPS);
        assert!(t.y < 0.0); // keeps going down into the glass
    }

    #[test]
    fn total_internal_reflection_past_critical_angle() {
        // Inside diamond (n = 2.42) the critical angle is asin(1 / 2.42) = 24.4 degrees.
        assert!((critical_angle_deg(2.42) - 24.4).abs() < 0.1);
        let normal = -Vec3::Y; // facing back into the stone
        let steep = Vec3::new(30f32.to_radians().sin(), 30f32.to_radians().cos(), 0.0);
        assert!(refract(steep, normal, 2.42).is_none()); // 30 > 24.4: trapped
        let shallow = Vec3::new(20f32.to_radians().sin(), 20f32.to_radians().cos(), 0.0);
        assert!(refract(shallow, normal, 2.42).is_some()); // 20 < 24.4: escapes
    }

    #[test]
    fn schlick_values() {
        // Glass head on: R0 = (0.5 / 2.5)^2 = 0.04. Diamond: (1.42 / 3.42)^2 = 0.172.
        assert!((schlick(1.0, 1.0, 1.5) - 0.04).abs() < EPS);
        assert!((schlick(1.0, 1.0, 2.42) - 0.1724).abs() < 1e-3);
        // Grazing: everything reflects.
        assert!((schlick(0.0, 1.0, 1.5) - 1.0).abs() < EPS);
    }

    #[test]
    fn beer_lambert_absorbs_more_over_longer_paths() {
        let sigma = Vec3::new(2.0, 0.5, 0.0);
        assert_eq!(beer_lambert(sigma, 0.0), Vec3::ONE);
        let a = beer_lambert(sigma, 1.0);
        assert!((a.x - (-2.0f32).exp()).abs() < EPS);
        assert_eq!(a.z, 1.0); // no absorption in that channel
        assert!(beer_lambert(sigma, 2.0).x < a.x);
    }
}
