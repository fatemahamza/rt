use std::rc::Rc;

use crate::color::Color;
use crate::material::{Metal, Lambertian, Dielactric};
use crate::hittable_list::HittableList;
use crate::sphere::Sphere;
use crate::vec3::Point3;
use crate::cube::Cube;
use crate::plane::Plane;
use crate::cylinder::Cylinder;
use crate::common;

pub fn random_scene() -> HittableList {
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

pub fn cube_scene() -> HittableList {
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

    world
}

pub fn cylinder_scene() -> HittableList {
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
    let small_cylinder_material = Rc::new(Lambertian::new(Color::new(0.8, 0.4, 0.2))); // orange
    world.add(Box::new(Cylinder::new_centered(
        Point3::new(-3.0, 0.0, 1.0),
        0.4,
        1.5,
        small_cylinder_material,
    )));

    world
}

pub fn plane_scene() -> HittableList {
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

pub fn all_objects_scene() -> HittableList {
    let mut world = HittableList::new();

    // Ground
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -100.0, 0.0),
        100.0,
        ground_material,
    )));

    // 1. Glass sphere (left-center)
    let sphere_material = Rc::new(Dielactric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(-2.0, 0.5, 0.0), // left side
        0.5,
        sphere_material,
    )));

    // 2. Red cube (center)
    let cube_material = Rc::new(Lambertian::new(Color::new(0.7, 0.3, 0.3)));
    world.add(Box::new(Cube::new_centered(
        Point3::new(0.0, 0.5, 0.0),
        1.0,
        cube_material
    )));

    // 3. Green cylinder (right)
    let cylinder_material = Rc::new(Metal::new(Color::new(0.6, 0.8, 0.3), 0.1)); // Green metal
    world.add(Box::new(Cylinder::new_centered(
        Point3::new(2.5, 0.0, 0.0),   // Right side
        0.4,                          // Radius
        1.5,                          // Height
        cylinder_material,
    )));

    // 4. Blue plane (backdrop)
    let plane_material = Rc::new(Metal::new(Color::new(0.4, 0.6, 0.8), 0.2)); // Blue metal
    world.add(Box::new(Plane::new_xy(
        -3.0, // Z position - behind all objects
        plane_material,
    )));

    world
}