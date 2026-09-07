mod ray;

use ray::{Mat4, Ray, Vec3};

fn main() {
    let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    println!("Original ray: {}", r);

    let p = r.position(2.0);
    println!("Point at t = 2.0: {}", p);

    let translate = Mat4::translation(1.0, 2.0, 3.0);
    let translated = r.transform(&translate);
    println!("Translated ray: {}", translated);

    let scale = Mat4::scaling(2.0, 2.0, 2.0);
    let scaled = r.transform(&scale);
    println!("Scaled ray: {}", scaled);
}
