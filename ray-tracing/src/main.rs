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

use std::io;
use std::rc::Rc;

use camera::Camera;
use color::Color;
use material::{Metal, Lambertian, Dielactric};
use hittable::{HitRecord, Hittable};
use hittable_list::HittableList;
use sphere::Sphere;
use ray::Ray;
use vec3::{Point3, Vec3};
use cube::Cube;
use plane::Plane;
use cylinder::Cylinder;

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

fn random_scene() -> HittableList {
    let mut world = HittableList::new();
 
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));
 
    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = common::random_double();
            let center = Point3::new(
                a as f64 + 0.9 * common::random_double(),
                0.2,
                b as f64 + 0.9 * common::random_double(),
            );
 
            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // Diffuse
                    let albedo = Color::random() * Color::random();
                    let sphere_material = Rc::new(Lambertian::new(albedo));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else if choose_mat < 0.95 {
                    // Metal
                    let albedo = Color::random_range(0.5, 1.0);
                    let fuzz = common::random_double_range(0.0, 0.5);
                    let sphere_material = Rc::new(Metal::new(albedo, fuzz));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else {
                    // Glass
                    let sphere_material = Rc::new(Dielactric::new(1.5));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                }
            }
        }
    }
 
    let material1 = Rc::new(Dielactric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        material1,
    )));
 
    let material2 = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.1)));
    world.add(Box::new(Sphere::new(
        Point3::new(-4.0, 1.0, 0.0),
        1.0,
        material2,
    )));
 
    let material3 = Rc::new(Metal::new(Color::new(0.7, 0.6, 0.5), 0.0));
    world.add(Box::new(Sphere::new(
        Point3::new(4.0, 1.0, 0.0),
        1.0,
        material3,
    )));
 
    world
}

fn cube_scene() -> HittableList {
    let mut world = HittableList::new();

    // Ground
    let ground_material = Rc::new(Lambertian::new(Color::new(0.3, 0.3, 0.3))); // darker ground
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.0, 0.0),
        100.0,
        ground_material,
    )));

    // Main cube 
    let cube_material = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.2))); // dark red
    world.add(Box::new(Cube::new_centered(
        Point3::new(0.0, 0.5, 0.0),  // Center position
        1.0,                         // Size: 1x1x1
        cube_material,
    )));

    let small_cube_material = Rc::new(Lambertian::new(Color::new(0.3, 0.7, 0.3)));
    world.add(Box::new(Cube::new_centered(
        Point3::new(-2.0, 0.25, 1.0),  // Offset position
        0.5,                           // 0.5x0.5x0.5 cube
        small_cube_material,
    )));

    // let plane_material = Rc::new(Lambertian::new(Color::new(0.2, 0.3, 0.4)));
    // world.add(Box::new(Plane::new_xy(
    //     0.5,                        
    //     plane_material,
    // )));


    // Vertical plane - positioned behind the cube (negative Z)
    // let plane_material = Rc::new(Lambertian::new(Color::new(0.2, 0.3, 0.4))); // dark blue
    // world.add(Box::new(Plane::new_xy(
    //     -3.0, // Z position
    //     plane_material,
    // )));

    world
}

fn cylinder_scene() -> HittableList {
    let mut world = HittableList::new();

    // Ground
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.0, 0.0),
        100.0,
        ground_material,
    )));

    // Main cylinder
    let cylinder_material = Rc::new(Metal::new(Color::new(0.6, 0.8, 0.3), 0.1)); // green metal
    world.add(Box::new(Cylinder::new_centered(
        Point3::new(0.0, 0.0, 0.0),
        0.8,
        2.0,
        cylinder_material,
    )));

    // Small cylinder
    let small_cylinder_material = Rc::new(Lambertian::new(Color::new(0.8, 0.4, 0.2))); // green metal
    world.add(Box::new(Cylinder::new_centered(
        Point3::new(-3.0, 0.0, 1.0),
        0.4,
        1.5,
        small_cylinder_material,
    )));

    world
}

fn plane_scene() -> HittableList {
    let mut world = HittableList::new();

    // Ground
    let ground_material = Rc::new(Lambertian::new(Color::new(0.2, 0.2, 0.2)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.0, 0.0),
        100.0,
        ground_material,
    )));

    // Vertical plane (wall) - positioned in front of camera view
    let plane_material = Rc::new(Metal::new(Color::new(0.2, 0.3, 0.1), 0.1)); // Green metal
    world.add(Box::new(Plane::new_xy(
        -2.0, // Z position - in front of camera view
        plane_material,
    )));

    // Add a Cube
    let cube_material = Rc::new(Lambertian::new(Color::new(0.2, 0.1, 0.1))); // dark red
    world.add(Box::new(Cube::new_centered(
        Point3::new(0.0, 0.5, 0.0),  // Center position
        1.0,                         // Size: 1x1x1
        cube_material,
    )));

    let small_cube_material = Rc::new(Lambertian::new(Color::new(0.1, 0.3, 0.1)));
    world.add(Box::new(Cube::new_centered(
        Point3::new(-2.0, 0.25, 1.0),  // Offset position
        0.5,                           // 0.5x0.5x0.5 cube
        small_cube_material,
    )));

    world
}

fn all_objects_scene() -> HittableList {
    let mut world = HittableList::new();

    // Ground
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.0, 0.0),
        100.0,
        ground_material,
    )));

    // Ground
    let sphere_material = Rc::new(Dielactric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(-2.0, 0.5, 0.0), // left side
        100.0,
        sphere_material,
    )));

    // Sphere
    let sphere2_material = Rc::new(Metal::new(Color::new(0.8, 0.6, 0.2), 0.0)); // Golden metal
    world.add(Box::new(Sphere::new(
        Point3::new(-2.0, 0.8, 0.5),  // Far left, slightly forward
        0.8,
        sphere2_material,
    )));

    // Cube
    let cube_material = Rc::new(Lambertian::new(Color::new(0.7, 0.3, 0.3)));
    world.add(Box::new(Cube::new_centered(
        Point3::new(0.0, 0.5, 0.0),
        1.0,
        cube_material
    )));

    // 3. Cylinder - Green metal
    let cylinder_material = Rc::new(Metal::new(Color::new(0.6, 0.8, 0.3), 0.1)); // Green metal
    world.add(Box::new(Cylinder::new_centered(
        Point3::new(2.5, 0.0, 0.0),   // Right side
        0.4,                          // Radius
        1.5,                          // Height
        cylinder_material,
    )));

    // 4. Plane (flat sheet) - Blue metal backdrop
    let plane_material = Rc::new(Metal::new(Color::new(0.4, 0.6, 0.8), 0.2)); // Blue metal
    world.add(Box::new(Plane::new_xy(
        -3.0, // Z position - behind all objects
        plane_material,
    )));

    world
}

fn main() {

    // Image
    const ASPECT_RATIO: f64 = 3.0 / 2.0;
    const IMAGE_WIDTH: i32 = 400;
    const IMAGE_HEIGHT: i32 = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as i32;
    const SAMPLES_PER_PIXEL: i32 = 128;
    const MAX_DEPTH: i32 = 25;

    // World

    //let world = random_scene();
    let world = all_objects_scene();

    // Camera
    let lookfrom = Point3::new(-6.0, 4.0, 6.0); // front
    //let lookfrom = Point3::new(0.0, 0.0, 10.0); // front
    //let lookfrom = Point3::new(6.0, 4.0, 6.0); // front
    let lookat = Point3::new(0.0, 0.0, 0.0); // origin
    // let lookfrom = Point3::new(4.0, 3.0, 4.0);  // Good angle to see both cylinders
    // let lookat = Point3::new(0.0, 1.0, 0.0);    // Look at cylinder middle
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
    let viewport_height = 2.0;
    let viewport_width = ASPECT_RATIO * viewport_height;
    let focal_length = 1.0;

    let origin = Point3::new(0.0, 0.0, 0.0);
    let horizontal = Vec3::new(viewport_width, 0.0, 0.0);
    let vertical = Vec3::new(0.0, viewport_height, 0.0);
    let lower_left_corner = origin - horizontal / 2.0 - vertical / 2.0 - Vec3::new(0.0, 0.0, focal_length);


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