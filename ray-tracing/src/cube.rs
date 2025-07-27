use std::rc::Rc;

use crate::material::Material;
use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::vec3::{self, Point3, Vec3};

pub struct Cube {
    min: Point3,  // Bottom-left-back corner
    max: Point3,  // Top-right-front corner
    mat: Rc<dyn Material>,
}

impl Cube {
    pub fn new(min: Point3, max: Point3, material: Rc<dyn Material>) -> Cube {
        Cube { min, max, mat: material }
    }

    // Helper constructor for cube with center and size
    pub fn new_centered(center: Point3, size: f64, material: Rc<dyn Material>) -> Cube {
        let half_size = size / 2.0;
        let min = Point3::new(
            center.x() - half_size,
            center.y() - half_size,
            center.z() - half_size,
        );
        let max = Point3::new(
            center.x() + half_size,
            center.y() + half_size,
            center.z() + half_size,
        );
        Cube::new(min, max, material)
    }
}

impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        // Ray-AABB intersection using slab method
        let inv_dir = Vec3::new(
            1.0 / ray.direction().x(),
            1.0 / ray.direction().y(),
            1.0 / ray.direction().z(),
        );

        // Calculate t values for each slab
        let t1 = (self.min.x() - ray.origin().x()) * inv_dir.x();
        let t2 = (self.max.x() - ray.origin().x()) * inv_dir.x();
        let t3 = (self.min.y() - ray.origin().y()) * inv_dir.y();
        let t4 = (self.max.y() - ray.origin().y()) * inv_dir.y();
        let t5 = (self.min.z() - ray.origin().z()) * inv_dir.z();
        let t6 = (self.max.z() - ray.origin().z()) * inv_dir.z();

        // Find the entry and exit points
        let tmin = f64::max(
            f64::max(f64::min(t1, t2), f64::min(t3, t4)),
            f64::min(t5, t6),
        );
        let tmax = f64::min(
            f64::min(f64::max(t1, t2), f64::max(t3, t4)),
            f64::max(t5, t6),
        );

        // Check if ray intersects the box
        if tmax < 0.0 || tmin > tmax {
            return false;
        }

        // Choose the closest valid intersection
        let t = if tmin >= t_min && tmin <= t_max {
            tmin
        } else if tmax >= t_min && tmax <= t_max {
            tmax
        } else {
            return false;
        };

        // Calculate hit point and normal
        rec.t = t;
        rec.p = ray.at(t);
        
        // Determine which face was hit and calculate normal
        let mut normal = Vec3::new(0.0, 0.0, 0.0);
        let eps = 1e-6;

        // Check which face was hit by comparing hit point to cube bounds
        if (rec.p.x() - self.min.x()).abs() < eps {
            normal = Vec3::new(-1.0, 0.0, 0.0); // Left face
        } else if (rec.p.x() - self.max.x()).abs() < eps {
            normal = Vec3::new(1.0, 0.0, 0.0);  // Right face
        } else if (rec.p.y() - self.min.y()).abs() < eps {
            normal = Vec3::new(0.0, -1.0, 0.0); // Bottom face
        } else if (rec.p.y() - self.max.y()).abs() < eps {
            normal = Vec3::new(0.0, 1.0, 0.0);  // Top face
        } else if (rec.p.z() - self.min.z()).abs() < eps {
            normal = Vec3::new(0.0, 0.0, -1.0); // Back face
        } else if (rec.p.z() - self.max.z()).abs() < eps {
            normal = Vec3::new(0.0, 0.0, 1.0);  // Front face
        }

        rec.set_face_normal(ray, normal);
        rec.mat = Some(self.mat.clone());
        
        true
    }
}