# Rust Ray Tracer

A physically-based ray tracer implemented in Rust, capable of rendering realistic 3D scenes with various geometric primitives and materials.

## Features

- **Multiple Geometric Primitives**: Spheres, cubes, cylinders, and infinite planes
- **Realistic Materials**: Lambertian (diffuse), metallic, and dielectric (glass) materials
- **Advanced Rendering**: Anti-aliasing, depth of field, and realistic lighting
- **Modular Scene System**: Pre-built scenes and easy scene creation
- **Configurable Camera**: Adjustable position, field of view, and depth of field

## Quick Start

1. **Build and run:**
   ```bash
   cargo run > output.ppm
   ```

2. **View the output:**
   - Open `output.ppm` in an image viewer that supports PPM format
   - Or convert to PNG: `convert output.ppm output.png` (requires ImageMagick)

## Creating Objects

### 1. Sphere
```rust
let sphere_material = Rc::new(Lambertian::new(Color::new(0.7, 0.3, 0.3))); // Red diffuse
world.add(Box::new(Sphere::new(
    Point3::new(0.0, 0.5, 0.0),  // Center position
    0.5,                         // Radius
    sphere_material,
)));
```

### 2. Cube
```rust
let cube_material = Rc::new(Metal::new(Color::new(0.8, 0.8, 0.9), 0.1)); // Metallic
world.add(Box::new(Cube::new_centered(
    Point3::new(2.0, 0.5, 0.0),  // Center position
    1.0,                         // Size (1x1x1)
    cube_material,
)));
```

### 3. Cylinder
```rust
let cylinder_material = Rc::new(Dielactric::new(1.5)); // Glass
world.add(Box::new(Cylinder::new_centered(
    Point3::new(-2.0, 0.0, 0.0), // Base center position
    0.8,                         // Radius
    2.0,                         // Height
    cylinder_material,
)));
```

### 4. Plane
```rust
let plane_material = Rc::new(Lambertian::new(Color::new(0.2, 0.3, 0.4))); // Blue diffuse

// Horizontal plane (floor/ceiling)
world.add(Box::new(Plane::new_xz(-1.0, plane_material.clone()))); // At y = -1.0

// Vertical planes (walls)
world.add(Box::new(Plane::new_yz(5.0, plane_material.clone()))); // At x = 5.0
world.add(Box::new(Plane::new_xy(-5.0, plane_material)));        // At z = -5.0
```

## Materials

### Lambertian (Diffuse)
Perfect matte surface that scatters light uniformly:
```rust
let material = Rc::new(Lambertian::new(Color::new(r, g, b)));
```

### Metal
Reflective surface with optional fuzziness:
```rust
let material = Rc::new(Metal::new(
    Color::new(r, g, b), // Metal color
    fuzz                 // 0.0 = perfect mirror, 1.0 = very fuzzy
));
```

### Dielectric (Glass)
Transparent material with refraction:
```rust
let material = Rc::new(Dielactric::new(
    1.5  // Index of refraction (1.5 for glass, 2.4 for diamond)
));
```

## Controlling Brightness

### Method 1: Adjust Material Colors
Make colors darker for lower brightness:
```rust
// Bright red
let bright = Rc::new(Lambertian::new(Color::new(0.8, 0.2, 0.2)));

// Dark red (lower brightness)
let dark = Rc::new(Lambertian::new(Color::new(0.3, 0.1, 0.1)));
```

### Method 2: Modify Sky Gradient
In the `ray_color` function, change the sky colors:
```rust
// Default (bright sky)
(1.0 - t) * Color::new(1.0, 1.0, 1.0) + t * Color::new(0.5, 0.7, 1.0)

// Darker sky
(1.0 - t) * Color::new(0.6, 0.6, 0.6) + t * Color::new(0.3, 0.4, 0.6)
```

### Method 3: Adjust Rendering Parameters
```rust
const SAMPLES_PER_PIXEL: i32 = 100;  // Lower = darker/noisier
const MAX_DEPTH: i32 = 25;           // Lower = darker (less bounces)
```

## Camera Controls

### Basic Camera Setup
```rust
let lookfrom = Point3::new(0.0, 2.0, 10.0);  // Camera position
let lookat = Point3::new(0.0, 0.0, 0.0);     // Look at point
let vup = Point3::new(0.0, 1.0, 0.0);        // Up vector
let vfov = 30.0;                              // Vertical field of view (degrees)
let aperture = 0.1;                           // Aperture size (depth of field)
let focus_dist = 10.0;                        // Focus distance

let cam = Camera::new(lookfrom, lookat, vup, vfov, ASPECT_RATIO, aperture, focus_dist);
```

### Camera Movement Examples

#### Front View
```rust
let lookfrom = Point3::new(0.0, 2.0, 10.0);
let lookat = Point3::new(0.0, 0.0, 0.0);
```

#### Side View
```rust
let lookfrom = Point3::new(10.0, 2.0, 0.0);
let lookat = Point3::new(0.0, 0.0, 0.0);
```

#### Top-Down View
```rust
let lookfrom = Point3::new(0.0, 10.0, 0.0);
let lookat = Point3::new(0.0, 0.0, 0.0);
```

#### Angled View
```rust
let lookfrom = Point3::new(5.0, 3.0, 5.0);
let lookat = Point3::new(0.0, 1.0, 0.0);
```

### Camera Parameters

- **`vfov`**: Field of view (20-60 degrees typical)
  - Lower = zoomed in, higher = wide angle
- **`aperture`**: Controls depth of field
  - 0.0 = everything in focus, higher = more blur
- **`focus_dist`**: Distance to focus plane
  - Objects at this distance will be sharp

## Pre-built Scenes

Switch between scenes in `main.rs`:

```rust
// Available scenes:
let world = random_scene();       // Complex scene with many spheres
let world = cube_scene();         // Simple cube demonstration
let world = cylinder_scene();     // Cylinder examples
let world = plane_scene();        // Plane and cube (darker)
let world = all_objects_scene();  // All primitives together
```

## Creating Custom Scenes

1. **Create a new scene function in `scenes.rs`:**
```rust
pub fn my_custom_scene() -> HittableList {
    let mut world = HittableList::new();
    
    // Add ground
    let ground = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(Point3::new(0.0, -100.0, 0.0), 100.0, ground)));
    
    // Add your objects here...
    
    world
}
```

2. **Use it in `main.rs`:**
```rust
let world = my_custom_scene();
```

## Rendering Quality Settings

### High Quality (Slow)
```rust
const IMAGE_WIDTH: i32 = 1200;
const SAMPLES_PER_PIXEL: i32 = 500;
const MAX_DEPTH: i32 = 50;
```

### Preview Quality (Fast)
```rust
const IMAGE_WIDTH: i32 = 400;
const SAMPLES_PER_PIXEL: i32 = 50;
const MAX_DEPTH: i32 = 25;
```

## Example: Complete Scene Setup

```rust
pub fn example_scene() -> HittableList {
    let mut world = HittableList::new();
    
    // Ground
    let ground = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.0)));
    world.add(Box::new(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0, ground)));
    
    // Glass sphere
    let glass = Rc::new(Dielactric::new(1.5));
    world.add(Box::new(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, glass)));
    
    // Metal cube  
    let metal = Rc::new(Metal::new(Color::new(0.8, 0.6, 0.2), 0.0));
    world.add(Box::new(Cube::new_centered(Point3::new(-1.0, 0.0, -1.0), 0.5, metal)));
    
    // Diffuse cylinder
    let diffuse = Rc::new(Lambertian::new(Color::new(0.7, 0.3, 0.3)));
    world.add(Box::new(Cylinder::new_centered(Point3::new(1.0, -0.5, -1.0), 0.3, 1.0, diffuse)));
    
    world
}
```

## Tips

1. **Start Simple**: Begin with basic scenes and gradually add complexity
2. **Test Quickly**: Use low quality settings for testing, high quality for final renders
3. **Mind the Coordinate System**: Y-up, right-handed coordinate system
4. **Lighting**: No explicit lights - illumination comes from sky gradient and material emission
5. **Performance**: Lower sample counts and resolution for faster iteration
6. **Materials**: Experiment with different material combinations for interesting effects

## File Structure

```
src/
├── main.rs           # Main rendering loop
├── scenes.rs         # Pre-built scenes
├── camera.rs         # Camera implementation
├── ray.rs           # Ray structure
├── vec3.rs          # 3D vector math
├── color.rs         # Color handling
├── material.rs      # Material types
├── hittable.rs      # Hit detection trait
├── hittable_list.rs # Object collections
├── sphere.rs        # Sphere primitive
├── cube.rs          # Cube primitive
├── cylinder.rs      # Cylinder primitive
├── plane.rs         # Plane primitive
└── common.rs        # Utilities
```

Enjoy creating beautiful ray-traced images!