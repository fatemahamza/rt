mod color;
mod vec3;
mod ray;
mod common;
mod hittable;
mod hittable_list;
mod sphere;
mod camera;
mod material;
mod cube;
mod plane;
mod cylinder;
mod scenes;

use std::io;

use camera::Camera;
use color::Color;
use hittable::{HitRecord, Hittable};
use ray::Ray;
use vec3::{Point3};

use scenes::*;
fn main() {

    // Image
    const ASPECT_RATIO: f64 = 3.0 / 2.0;
    const IMAGE_WIDTH: i32 = 400;
    const IMAGE_HEIGHT: i32 = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as i32;
    const SAMPLES_PER_PIXEL: i32 = 128;
    const MAX_DEPTH: i32 = 25;

    // World
    let world = all_objects_scene();  // You can easily switch between scenes
    // let world = random_scene();
    // let world = cube_scene();
    // let world = cylinder_scene();
    // let world = plane_scene();

    // Camera
    //let lookfrom = Point3::new(6.0, 4.0, 6.0); // front
    let lookfrom = Point3::new(0.0, 0.0, 10.0); // front
    //let lookfrom = Point3::new(6.0, 4.0, 6.0); // front
    let lookat = Point3::new(0.0, 0.0, 0.0); // origin
    let vup = Point3::new(0.0, 1.0, 0.0);
    let dist_to_focus = 10.0;
    let aperture = 0.1;

    let cam = Camera::new(
        lookfrom,
        lookat,
        vup,
        30.0,
        ASPECT_RATIO,
        aperture,
        dist_to_focus,
    );

    // Render
    println!("P3\n{} {}\n255\n", IMAGE_WIDTH, IMAGE_HEIGHT);

    // make it multi threaded so it's faster
    for j in (0..IMAGE_HEIGHT).rev() {                    // rows (top to bottom)
        eprint!("\rScanlines remaining: {} ", j);
        for i in 0..IMAGE_WIDTH {                         // columns (left to right)
            let mut pixel_color = Color::new(0.0, 0.0, 0.0);
             for _ in 0..SAMPLES_PER_PIXEL {
                let u = (i as f64 + common::random_double()) / (IMAGE_WIDTH - 1) as f64;
                let v = (j as f64 + common::random_double()) / (IMAGE_HEIGHT - 1) as f64;
                let r = cam.get_ray(u, v);
                 pixel_color += ray_color(&r, &world, MAX_DEPTH);
            }
            color::write_color(&mut io::stdout(), pixel_color, SAMPLES_PER_PIXEL);
        }
    }
    eprint!("\nDone \n");

}

fn hit_sphere(center: Point3, radius: f64, r: &Ray) -> f64 {
    let oc = r.origin() - center;
    let a = r.direction().length_squared();
    let half_b = vec3::dot(oc, r.direction());
    let c = oc.length_squared() - radius * radius;
    let discriminant = half_b * half_b - a * c;
    if discriminant < 0.0 {
        -1.0
    } else {
         (-half_b - f64::sqrt(discriminant)) / a
    }
}

fn ray_color(r: &Ray, world: &dyn Hittable, depth: i32) -> Color {
    // If we've exceeded the ray bounce limit, no more light is gathered
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0);
    }

    let mut rec = HitRecord::new();
    if world.hit(r, 0.001, common::INFINITY, &mut rec) {
        let mut attenuation = Color::default();
        let mut scattered = Ray::default();
        if rec.mat.as_ref().unwrap().scatter(r, &rec, &mut attenuation, &mut scattered) {
            return attenuation * ray_color(&scattered, world, depth - 1);
        }
        return Color::new(0.0, 0.0, 0.0);
    }
    
    let unit_direction = vec3::unit_vector(r.direction());
    let t = 0.5 * (unit_direction.y() + 1.0);
    (1.0 - t) * Color::new(1.0, 1.0, 1.0) + t * Color::new(0.5, 0.7, 1.0)
}
