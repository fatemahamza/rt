use std::rc::Rc;

use crate::material::Material;
use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::vec3::{self, Point3, Vec3};

pub struct Plane {
    point: Point3,    // A point on the plane
    normal: Vec3,     // Normal vector (should be unit vector)
    mat: Rc<dyn Material>,
}

impl Plane {
    pub fn new(point: Point3, normal: Vec3, material: Rc<dyn Material>) -> Plane {
        Plane { 
            point, 
            normal: vec3::unit_vector(normal),  // Ensure normal is unit vector
            mat: material 
        }
    }

    // Helper constructor for XZ plane (horizontal plane at given Y height)
    pub fn new_xz(y: f64, material: Rc<dyn Material>) -> Plane {
        Plane::new(
            Point3::new(0.0, y, 0.0),  // Point on the plane
            Vec3::new(0.0, 1.0, 0.0),  // Normal pointing up
            material,
        )
    }

    // Helper constructor for YZ plane (vertical plane at given X position)
    pub fn new_yz(x: f64, material: Rc<dyn Material>) -> Plane {
        Plane::new(
            Point3::new(x, 0.0, 0.0),  // Point on the plane
            Vec3::new(1.0, 0.0, 0.0),  // Normal pointing along X
            material,
        )
    }

    // Helper constructor for XY plane (vertical plane at given Z position)
    pub fn new_xy(z: f64, material: Rc<dyn Material>) -> Plane {
        Plane::new(
            Point3::new(0.0, 0.0, z),  // Point on the plane
            Vec3::new(0.0, 0.0, 1.0),  // Normal pointing along Z
            material,
        )
    }
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        // Ray-plane intersection
        // Ray: P(t) = origin + t * direction
        // Plane: dot(normal, P - point) = 0
        // Substituting: dot(normal, origin + t * direction - point) = 0
        // Solving for t: t = dot(normal, point - origin) / dot(normal, direction)
        
        let denom = vec3::dot(self.normal, ray.direction());
        
        // If ray is parallel to plane (denom ≈ 0), no intersection
        if denom.abs() < 1e-8 {
            return false;
        }
        
        let t = vec3::dot(self.normal, self.point - ray.origin()) / denom;
        
        // Check if intersection is within valid range
        if t < t_min || t > t_max {
            return false;
        }
        
        // Calculate hit point and set record
        rec.t = t;
        rec.p = ray.at(t);
        rec.set_face_normal(ray, self.normal);
        rec.mat = Some(self.mat.clone());
        
        true
    }
}