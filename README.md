# Planets Simulation

A Rust solar system visualization built with `macroquad`.

It simulates:

- The Sun, Mercury, Venus, Earth, Mars, Jupiter, and Saturn
- Elliptical planetary orbits
- A toggleable `2D` and `3D` view
- The asteroid belt between Mars and Jupiter
- The Kuiper belt beyond Saturn
- Labels for planets and major belts

## Screenshots

### 3D View

![3D view](screenshots/planets-3d.png)

### 2D View

![2D view](screenshots/planets-2d.png)

## Run

From the project root:

```bash
cargo run
```

## Controls

### General

- `Tab`: toggle between `2D` and `3D`
- `Up`: increase simulation time scale by `10x`
- `Down`: decrease simulation time scale by `10x`
- `Space`: reset simulation time scale to `1x real time`
- `Esc`: quit

### 3D View

- `Click + drag`: orbit the camera
- `Two-finger scroll`: zoom
- `Left / Right`: keyboard camera orbit fallback
- `W / S`: keyboard camera tilt fallback
- `Q / E`: keyboard zoom fallback

## What It Shows

- Real-time-inspired orbital timing
- Elliptical orbit guides
- Planet trails
- Saturn ring rendering
- On-screen labels for planets, the asteroid belt, and the Kuiper belt

## Project Layout

- [src/main.rs](/Users/dalestone/Documents/Code/Games/Planets/src/main.rs): simulation and rendering code
- [Cargo.toml](/Users/dalestone/Documents/Code/Games/Planets/Cargo.toml): crate configuration

## Notes

- The scale is intentionally adjusted for readability rather than strict physical size accuracy.
- The belts are stylized deterministic particle bands rather than individually simulated bodies.
- The app supports an internal screenshot capture mode for regenerating the checked-in PNGs:
  `CAPTURE_SCREENSHOTS=1 cargo run`
