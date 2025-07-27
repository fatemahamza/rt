use std::rc::Rc;

use crate::material::Material;
use crate::hittable::{Hittable, HitRecord};
use crate::ray::Ray;
use crate::vec3::{self, Point3, Vec3};

pub struct Cylinder {
    center: Point3,
    radius: f64,
    height: f64,
    mat: Rc<dyn Material>,
}

impl Cylinder {
    pub fn new(center: Point3, radius: f64, height: f64, material: Rc<dyn Material>) -> Cylinder {
        Cylinder { center, radius, height, mat: material }
    }

    // Helper constructor for cylinder with center at base
    pub fn new_centered(center_base: Point3, radius: f64, height: f64, material: Rc<dyn Material>) -> Cylinder {
        Cylinder::new(center_base, radius, height, material)
    }
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut closest_t = t_max;
        let mut hit_anything = false;
        let mut temp_rec = HitRecord::new();

        // Check curved surface
        let oc = ray.origin() - self.center;
        let a = ray.direction().x() * ray.direction().x() + ray.direction().z() * ray.direction().z();
        let b = 2.0 * (oc.x() * ray.direction().x() + oc.z() * ray.direction().z());
        let c = oc.x() * oc.x() + oc.z() * oc.z() - self.radius * self.radius;
        
        let discriminant = b * b - 4.0 * a * c;
        
        if discriminant >= 0.0 {
            let sqrt_discriminant = f64::sqrt(discriminant);
            
            // Try both roots for curved surface
            for &sign in &[-1.0, 1.0] {
                let root = (-b + sign * sqrt_discriminant) / (2.0 * a);
                if root >= t_min && root < closest_t {
                    let hit_point = ray.at(root);
                    let y_local = hit_point.y() - self.center.y();
                    
                    // Check if within cylinder height
                    if y_local >= 0.0 && y_local <= self.height {
                        temp_rec.t = root;
                        temp_rec.p = hit_point;
                        
                        // Normal for curved surface
                        let outward_normal = Vec3::new(
                            (hit_point.x() - self.center.x()) / self.radius,
                            0.0,
                            (hit_point.z() - self.center.z()) / self.radius,
                        );
                        
                        temp_rec.set_face_normal(ray, outward_normal);
                        temp_rec.mat = Some(self.mat.clone());
                        
                        hit_anything = true;
                        closest_t = root;
                        *rec = temp_rec.clone();
                    }
                }
            }
        }
        
        // 2. Check bottom cap (at y = center.y)
        if ray.direction().y().abs() > 1e-8 {
            let t = (self.center.y() - ray.origin().y()) / ray.direction().y();
            if t >= t_min && t < closest_t {
                let hit_point = ray.at(t);
                let dx = hit_point.x() - self.center.x();
                let dz = hit_point.z() - self.center.z();
                
                if dx * dx + dz * dz <= self.radius * self.radius {
                    temp_rec.t = t;
                    temp_rec.p = hit_point;
                    temp_rec.set_face_normal(ray, Vec3::new(0.0, -1.0, 0.0)); // Bottom normal
                    temp_rec.mat = Some(self.mat.clone());
                    
                    hit_anything = true;
                    closest_t = t;
                    *rec = temp_rec.clone();
                }
            }
        }
        
        // 3. Check top cap (at y = center.y + height)
        if ray.direction().y().abs() > 1e-8 {
            let t = (self.center.y() + self.height - ray.origin().y()) / ray.direction().y();
            if t >= t_min && t < closest_t {
                let hit_point = ray.at(t);
                let dx = hit_point.x() - self.center.x();
                let dz = hit_point.z() - self.center.z();
                
                if dx * dx + dz * dz <= self.radius * self.radius {
                    temp_rec.t = t;
                    temp_rec.p = hit_point;
                    temp_rec.set_face_normal(ray, Vec3::new(0.0, 1.0, 0.0)); // Top normal
                    temp_rec.mat = Some(self.mat.clone());
                    
                    hit_anything = true;
                    *rec = temp_rec.clone();
                }
            }
        }
        
        hit_anything
    }
}