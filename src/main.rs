use macroquad::prelude::*;
use std::env;
use std::f64::consts::TAU;

const TRAIL_LENGTH: usize = 180;
const EARTH_SPEED_KM_S: f64 = 29.78;
const DEFAULT_TIME_SCALE: f64 = 1.0;
const ORBIT_SEGMENTS: usize = 180;
const CAMERA_DISTANCE_MIN: f32 = 70.0;
const CAMERA_DISTANCE_MAX: f32 = 320.0;
const ASTEROID_BELT_COUNT: usize = 180;
const ASTEROID_BELT_INNER_AU: f64 = 2.2;
const ASTEROID_BELT_OUTER_AU: f64 = 3.4;
const KUIPER_BELT_COUNT: usize = 220;
const KUIPER_BELT_INNER_AU: f64 = 11.5;
const KUIPER_BELT_OUTER_AU: f64 = 17.5;
const CAMERA_FOVY_DEG: f32 = 45.0;

#[derive(Clone)]
struct Body {
    name: &'static str,
    position: Vec3,
    speed_km_s: f64,
    semi_major_au: f64,
    eccentricity: f64,
    orbital_period_days: f64,
    periapsis_angle: f64,
    inclination_deg: f64,
    mean_anomaly: f64,
    radius: f32,
    color: Color,
    trail: Vec<Vec3>,
}

impl Body {
    fn new(spec: &PlanetSpec, mean_anomaly: f64) -> Self {
        Self {
            name: spec.name,
            position: orbit_position(
                spec.semi_major_au,
                spec.eccentricity,
                spec.periapsis_angle,
                spec.inclination_deg,
                mean_anomaly,
            ),
            speed_km_s: spec.orbit_speed_km_s,
            semi_major_au: spec.semi_major_au,
            eccentricity: spec.eccentricity,
            orbital_period_days: spec.orbital_period_days,
            periapsis_angle: spec.periapsis_angle,
            inclination_deg: spec.inclination_deg,
            mean_anomaly,
            radius: spec.draw_radius,
            color: spec.color,
            trail: Vec::new(),
        }
    }
}

struct PlanetSpec {
    name: &'static str,
    semi_major_au: f64,
    eccentricity: f64,
    orbital_period_days: f64,
    periapsis_angle: f64,
    inclination_deg: f64,
    orbit_speed_km_s: f64,
    draw_radius: f32,
    color: Color,
}

struct CameraState {
    yaw: f32,
    pitch: f32,
    distance: f32,
    last_pointer: Option<(f32, f32)>,
}

#[derive(Clone, Copy)]
enum ViewMode {
    TwoD,
    ThreeD,
}

struct CaptureMode {
    enabled: bool,
    frame: u32,
}

#[macroquad::main("Sun And Planets 3D")]
async fn main() {
    let mut bodies = create_solar_system();
    let mut time_scale = DEFAULT_TIME_SCALE;
    let mut view_mode = ViewMode::ThreeD;
    let mut capture_mode = CaptureMode {
        enabled: env::var("CAPTURE_SCREENSHOTS").ok().as_deref() == Some("1"),
        frame: 0,
    };
    let mut camera = CameraState {
        yaw: 0.75,
        pitch: 0.55,
        distance: 128.0,
        last_pointer: None,
    };

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_pressed(KeyCode::Up) {
            time_scale *= 10.0;
        }
        if is_key_pressed(KeyCode::Down) {
            time_scale = (time_scale / 10.0).max(1.0);
        }
        if is_key_pressed(KeyCode::Space) {
            time_scale = DEFAULT_TIME_SCALE;
        }
        if is_key_pressed(KeyCode::Tab) {
            view_mode = match view_mode {
                ViewMode::TwoD => ViewMode::ThreeD,
                ViewMode::ThreeD => ViewMode::TwoD,
            };
        }

        if matches!(view_mode, ViewMode::ThreeD) {
            update_camera(&mut camera);
        }

        let dt_seconds = f64::from(get_frame_time()) * time_scale;
        step_simulation(&mut bodies, dt_seconds);
        render(&bodies, time_scale, &camera, view_mode);
        if handle_capture_mode(&mut capture_mode, &mut view_mode) {
            break;
        }
        next_frame().await;
    }
}

fn create_solar_system() -> Vec<Body> {
    let mut bodies = vec![Body {
        name: "Sun",
        position: vec3(0.0, 0.0, 0.0),
        speed_km_s: 0.0,
        semi_major_au: 0.0,
        eccentricity: 0.0,
        orbital_period_days: 0.0,
        periapsis_angle: 0.0,
        inclination_deg: 0.0,
        mean_anomaly: 0.0,
        radius: 10.0,
        color: GOLD,
        trail: Vec::new(),
    }];

    let planets = planet_specs();
    for (index, spec) in planets.iter().enumerate() {
        let mean_anomaly = index as f64 * (TAU / 7.0);
        bodies.push(Body::new(spec, mean_anomaly));
    }

    bodies
}

fn step_simulation(bodies: &mut [Body], dt_seconds: f64) {
    for body in bodies.iter_mut().skip(1) {
        let mean_motion = TAU / (body.orbital_period_days * 86_400.0);
        body.mean_anomaly = (body.mean_anomaly + mean_motion * dt_seconds) % TAU;
        body.position = orbit_position(
            body.semi_major_au,
            body.eccentricity,
            body.periapsis_angle,
            body.inclination_deg,
            body.mean_anomaly,
        );
        body.trail.push(body.position);
        if body.trail.len() > TRAIL_LENGTH {
            body.trail.remove(0);
        }
    }
}

fn render(bodies: &[Body], time_scale: f64, camera: &CameraState, view_mode: ViewMode) {
    clear_background(Color::from_rgba(7, 10, 20, 255));
    draw_background_stars();

    match view_mode {
        ViewMode::ThreeD => {
            let camera_position = camera_position(camera);
            set_camera(&Camera3D {
                position: camera_position,
                up: vec3(0.0, 1.0, 0.0),
                target: vec3(0.0, 0.0, 0.0),
                fovy: CAMERA_FOVY_DEG,
                ..Default::default()
            });

            draw_grid(
                24,
                6.0,
                Color::from_rgba(28, 38, 62, 255),
                Color::from_rgba(12, 18, 30, 255),
            );
            draw_orbit_guides_3d(&planet_specs());
            draw_asteroid_belt_3d();
            draw_kuiper_belt_3d();

            for body in bodies {
                let trail_color = Color {
                    a: 0.35,
                    ..body.color
                };
                for segment in body.trail.windows(2) {
                    draw_line_3d(segment[0], segment[1], trail_color);
                }
            }

            for body in bodies {
                draw_sphere(body.position, body.radius, None, body.color);
                draw_sphere_wires(body.position, body.radius, None, WHITE);

                if body.name == "Saturn" {
                    draw_saturn_ring(body.position, body.radius + 5.0, body.color);
                }
            }

            set_default_camera();
            draw_labels_3d(bodies, camera_position);
        }
        ViewMode::TwoD => {
            render_2d(bodies);
        }
    }

    draw_hud(bodies, time_scale, view_mode);
}

fn render_2d(bodies: &[Body]) {
    let center = vec2(screen_width() * 0.5, screen_height() * 0.55);
    let scale = (screen_height().min(screen_width()) * 0.34) / 70.0;

    draw_orbit_guides_2d(center, scale, &planet_specs());
    draw_asteroid_belt_2d(center, scale);
    draw_kuiper_belt_2d(center, scale);

    for body in bodies {
        let trail_color = Color {
            a: 0.35,
            ..body.color
        };
        for segment in body.trail.windows(2) {
            let start = project_2d(segment[0], center, scale);
            let end = project_2d(segment[1], center, scale);
            draw_line(start.x, start.y, end.x, end.y, 1.5, trail_color);
        }
    }

    for body in bodies {
        let pos = project_2d(body.position, center, scale);
        let radius = if body.name == "Sun" {
            body.radius * 0.9
        } else {
            (body.radius * 1.45).max(2.2)
        };
        draw_circle(pos.x, pos.y, radius, body.color);
        draw_circle_lines(pos.x, pos.y, radius, 1.4, WHITE);

        if body.name == "Saturn" {
            draw_ellipse_lines(
                pos.x,
                pos.y,
                radius + 4.0,
                radius + 1.6,
                0.0,
                1.5,
                body.color,
            );
        }
    }

    draw_labels_2d(bodies, center, scale);
    draw_text(
        "Asteroid Belt",
        center.x + orbit_radius_to_world(ASTEROID_BELT_OUTER_AU) * scale * 0.16,
        center.y - orbit_radius_to_world(ASTEROID_BELT_OUTER_AU) * scale * 0.36,
        18.0,
        Color::from_rgba(204, 178, 140, 255),
    );
    draw_text(
        "Kuiper Belt",
        center.x + orbit_radius_to_world(KUIPER_BELT_OUTER_AU) * scale * 0.55,
        center.y - orbit_radius_to_world(KUIPER_BELT_OUTER_AU) * scale * 0.72,
        18.0,
        Color::from_rgba(176, 196, 220, 255),
    );
}

fn draw_hud(bodies: &[Body], time_scale: f64, view_mode: ViewMode) {
    let panel = Rect::new(20.0, 20.0, 350.0, 300.0);
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        Color::from_rgba(12, 18, 35, 190),
    );
    draw_rectangle_lines(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        2.0,
        Color::from_rgba(95, 122, 170, 255),
    );

    draw_text("Solar System Sim", 36.0, 52.0, 30.0, GOLD);
    draw_text(
        match view_mode {
            ViewMode::TwoD => "2D orbital map",
            ViewMode::ThreeD => "3D elliptical orbits",
        },
        36.0,
        80.0,
        22.0,
        LIGHTGRAY,
    );
    draw_text("Tab toggles 2D / 3D", 36.0, 108.0, 20.0, LIGHTGRAY);
    draw_text(
        match view_mode {
            ViewMode::TwoD => "Up/Down time  Space reset",
            ViewMode::ThreeD => "Drag orbit  Scroll zoom  Space reset",
        },
        36.0,
        132.0,
        20.0,
        LIGHTGRAY,
    );
    draw_text(
        &format!("Time scale: {}", format_time_scale(time_scale)),
        36.0,
        160.0,
        22.0,
        LIGHTGRAY,
    );
    draw_text(
        &format!("Earth speed: {:.1} km/s", EARTH_SPEED_KM_S),
        36.0,
        188.0,
        22.0,
        LIGHTGRAY,
    );
    draw_text(
        "Asteroid belt included",
        36.0,
        212.0,
        20.0,
        Color::from_rgba(204, 178, 140, 255),
    );
    draw_text(
        "Kuiper belt included",
        36.0,
        234.0,
        20.0,
        Color::from_rgba(176, 196, 220, 255),
    );

    let speed_lines = [
        speed_line(bodies, "Mercury"),
        speed_line(bodies, "Venus"),
        speed_line(bodies, "Mars"),
        speed_line(bodies, "Jupiter"),
        speed_line(bodies, "Saturn"),
    ];
    draw_text(&speed_lines[0], 36.0, 258.0, 20.0, GRAY);
    draw_text(&speed_lines[1], 36.0, 282.0, 20.0, LIGHTGRAY);
    draw_text(&speed_lines[2], 196.0, 258.0, 20.0, LIGHTGRAY);
    draw_text(&speed_lines[3], 196.0, 282.0, 20.0, LIGHTGRAY);
    draw_text(&speed_lines[4], 36.0, 306.0, 20.0, LIGHTGRAY);
}

fn draw_background_stars() {
    let stars = [
        vec2(70.0, 90.0),
        vec2(190.0, 160.0),
        vec2(330.0, 70.0),
        vec2(540.0, 120.0),
        vec2(680.0, 60.0),
        vec2(820.0, 180.0),
        vec2(960.0, 90.0),
        vec2(1120.0, 145.0),
        vec2(140.0, 420.0),
        vec2(280.0, 600.0),
        vec2(460.0, 520.0),
        vec2(640.0, 660.0),
        vec2(910.0, 500.0),
        vec2(1080.0, 610.0),
    ];

    for star in stars {
        let x = star.x % screen_width().max(1.0);
        let y = star.y % screen_height().max(1.0);
        draw_circle(x, y, 1.5, WHITE);
    }
}

fn draw_orbit_guides_3d(planets: &[PlanetSpec]) {
    for planet in planets {
        draw_orbit_path(
            planet.semi_major_au,
            planet.eccentricity,
            planet.periapsis_angle,
            planet.inclination_deg,
            Color::from_rgba(70, 86, 120, 120),
        );
    }
}

fn draw_kuiper_belt_3d() {
    for point in kuiper_belt_points() {
        draw_sphere(point, 0.45, None, Color::from_rgba(155, 180, 210, 120));
    }
}

fn draw_asteroid_belt_3d() {
    for point in asteroid_belt_points() {
        draw_sphere(point, 0.28, None, Color::from_rgba(182, 152, 118, 125));
    }
}

fn draw_orbit_guides_2d(center: Vec2, scale: f32, planets: &[PlanetSpec]) {
    for planet in planets {
        let mut previous = project_2d(
            orbit_position(
                planet.semi_major_au,
                planet.eccentricity,
                planet.periapsis_angle,
                planet.inclination_deg,
                0.0,
            ),
            center,
            scale,
        );

        for step in 1..=ORBIT_SEGMENTS {
            let mean_anomaly = TAU * step as f64 / ORBIT_SEGMENTS as f64;
            let current = project_2d(
                orbit_position(
                    planet.semi_major_au,
                    planet.eccentricity,
                    planet.periapsis_angle,
                    planet.inclination_deg,
                    mean_anomaly,
                ),
                center,
                scale,
            );
            draw_line(
                previous.x,
                previous.y,
                current.x,
                current.y,
                1.0,
                Color::from_rgba(70, 86, 120, 120),
            );
            previous = current;
        }
    }
}

fn draw_kuiper_belt_2d(center: Vec2, scale: f32) {
    for point in kuiper_belt_points() {
        let projected = project_2d(point, center, scale);
        draw_circle(
            projected.x,
            projected.y,
            1.1,
            Color::from_rgba(155, 180, 210, 140),
        );
    }
}

fn draw_asteroid_belt_2d(center: Vec2, scale: f32) {
    for point in asteroid_belt_points() {
        let projected = project_2d(point, center, scale);
        draw_circle(
            projected.x,
            projected.y,
            0.9,
            Color::from_rgba(182, 152, 118, 150),
        );
    }
}

fn draw_labels_2d(bodies: &[Body], center: Vec2, scale: f32) {
    for body in bodies {
        let pos = project_2d(body.position, center, scale);
        let x_offset = if body.name == "Sun" { 14.0 } else { 10.0 };
        let y_offset = if body.name == "Sun" { -12.0 } else { -8.0 };
        draw_text(
            body.name,
            pos.x + x_offset,
            pos.y + y_offset,
            18.0,
            label_color(body.name),
        );
    }
}

fn draw_labels_3d(bodies: &[Body], camera_position: Vec3) {
    for body in bodies {
        if let Some(screen_pos) = project_3d_to_screen(body.position, camera_position) {
            draw_text(
                body.name,
                screen_pos.x + 10.0,
                screen_pos.y - body.radius - 6.0,
                18.0,
                label_color(body.name),
            );
        }
    }

    if let Some(screen_pos) = project_3d_to_screen(
        vec3(
            orbit_radius_to_world(ASTEROID_BELT_OUTER_AU) * 0.42,
            0.0,
            0.0,
        ),
        camera_position,
    ) {
        draw_text(
            "Asteroid Belt",
            screen_pos.x,
            screen_pos.y - 12.0,
            18.0,
            Color::from_rgba(204, 178, 140, 255),
        );
    }

    if let Some(screen_pos) = project_3d_to_screen(
        vec3(orbit_radius_to_world(KUIPER_BELT_OUTER_AU) * 0.65, 0.0, 0.0),
        camera_position,
    ) {
        draw_text(
            "Kuiper Belt",
            screen_pos.x,
            screen_pos.y - 12.0,
            18.0,
            Color::from_rgba(176, 196, 220, 255),
        );
    }
}

fn body_by_name<'a>(bodies: &'a [Body], name: &str) -> Option<&'a Body> {
    bodies.iter().find(|body| body.name == name)
}

fn speed_line(bodies: &[Body], name: &str) -> String {
    match body_by_name(bodies, name) {
        Some(body) => format!("{name:<8} {:>4.1}", body.speed_km_s),
        None => format!("{name:<8}  -- "),
    }
}

fn planet_specs() -> [PlanetSpec; 6] {
    [
        PlanetSpec {
            name: "Mercury",
            semi_major_au: 0.387,
            eccentricity: 0.2056,
            orbital_period_days: 87.97,
            periapsis_angle: 0.15,
            inclination_deg: 7.0,
            orbit_speed_km_s: 47.9,
            draw_radius: 1.8,
            color: GRAY,
        },
        PlanetSpec {
            name: "Venus",
            semi_major_au: 0.723,
            eccentricity: 0.0068,
            orbital_period_days: 224.70,
            periapsis_angle: 0.55,
            inclination_deg: 3.4,
            orbit_speed_km_s: 35.0,
            draw_radius: 2.3,
            color: Color::from_rgba(215, 176, 104, 255),
        },
        PlanetSpec {
            name: "Earth",
            semi_major_au: 1.0,
            eccentricity: 0.0167,
            orbital_period_days: 365.26,
            periapsis_angle: 1.0,
            inclination_deg: 0.0,
            orbit_speed_km_s: EARTH_SPEED_KM_S,
            draw_radius: 2.5,
            color: BLUE,
        },
        PlanetSpec {
            name: "Mars",
            semi_major_au: 1.524,
            eccentricity: 0.0934,
            orbital_period_days: 686.98,
            periapsis_angle: 1.6,
            inclination_deg: 1.85,
            orbit_speed_km_s: 24.1,
            draw_radius: 2.1,
            color: Color::from_rgba(201, 98, 66, 255),
        },
        PlanetSpec {
            name: "Jupiter",
            semi_major_au: 5.203,
            eccentricity: 0.0489,
            orbital_period_days: 4332.59,
            periapsis_angle: 2.3,
            inclination_deg: 1.3,
            orbit_speed_km_s: 13.1,
            draw_radius: 4.4,
            color: Color::from_rgba(210, 163, 111, 255),
        },
        PlanetSpec {
            name: "Saturn",
            semi_major_au: 9.537,
            eccentricity: 0.0565,
            orbital_period_days: 10759.22,
            periapsis_angle: 2.9,
            inclination_deg: 2.49,
            orbit_speed_km_s: 9.7,
            draw_radius: 3.8,
            color: Color::from_rgba(219, 201, 142, 255),
        },
    ]
}

fn orbit_position(
    semi_major_au: f64,
    eccentricity: f64,
    periapsis_angle: f64,
    inclination_deg: f64,
    mean_anomaly: f64,
) -> Vec3 {
    let eccentric_anomaly = solve_kepler(mean_anomaly, eccentricity);
    let semi_major = orbit_radius_to_world(semi_major_au);
    let semi_minor = semi_major * (1.0 - eccentricity * eccentricity).sqrt() as f32;
    let center_offset = semi_major * eccentricity as f32;

    let local = vec3(
        semi_major * eccentric_anomaly.cos() as f32 - center_offset,
        0.0,
        semi_minor * eccentric_anomaly.sin() as f32,
    );
    rotate_orbit(local, periapsis_angle as f32, inclination_deg as f32)
}

fn orbit_radius_to_world(orbit_radius_au: f64) -> f32 {
    10.0 + orbit_radius_au.powf(0.72) as f32 * 18.0
}

fn draw_orbit_path(
    semi_major_au: f64,
    eccentricity: f64,
    periapsis_angle: f64,
    inclination_deg: f64,
    color: Color,
) {
    let mut previous = orbit_position(
        semi_major_au,
        eccentricity,
        periapsis_angle,
        inclination_deg,
        0.0,
    );

    for step in 1..=ORBIT_SEGMENTS {
        let mean_anomaly = TAU * step as f64 / ORBIT_SEGMENTS as f64;
        let current = orbit_position(
            semi_major_au,
            eccentricity,
            periapsis_angle,
            inclination_deg,
            mean_anomaly,
        );
        draw_line_3d(previous, current, color);
        previous = current;
    }
}

fn solve_kepler(mean_anomaly: f64, eccentricity: f64) -> f64 {
    let mut eccentric_anomaly = mean_anomaly;
    for _ in 0..6 {
        let numerator = eccentric_anomaly - eccentricity * eccentric_anomaly.sin() - mean_anomaly;
        let denominator = 1.0 - eccentricity * eccentric_anomaly.cos();
        eccentric_anomaly -= numerator / denominator;
    }
    eccentric_anomaly
}

fn rotate_orbit(point: Vec3, periapsis_angle: f32, inclination_deg: f32) -> Vec3 {
    let tilted = Mat4::from_rotation_x(inclination_deg.to_radians()).transform_point3(point);
    Mat4::from_rotation_y(periapsis_angle).transform_point3(tilted)
}

fn format_time_scale(time_scale: f64) -> String {
    if (time_scale - 1.0).abs() < f64::EPSILON {
        "1x real time".to_string()
    } else if time_scale < 60.0 {
        format!("{time_scale:.0}x")
    } else if time_scale < 86_400.0 {
        format!("{:.1} min/sec", time_scale / 60.0)
    } else {
        format!("{:.1} days/sec", time_scale / 86_400.0)
    }
}

fn handle_capture_mode(capture_mode: &mut CaptureMode, view_mode: &mut ViewMode) -> bool {
    if !capture_mode.enabled {
        return false;
    }

    capture_mode.frame += 1;
    match capture_mode.frame {
        20 => {
            get_screen_data().export_png("screenshots/planets-3d.png");
        }
        30 => {
            *view_mode = ViewMode::TwoD;
        }
        50 => {
            get_screen_data().export_png("screenshots/planets-2d.png");
        }
        55 => return true,
        _ => {}
    }

    false
}

fn update_camera(camera: &mut CameraState) {
    let (mouse_x, mouse_y) = mouse_position();
    if is_mouse_button_down(MouseButton::Left) {
        if let Some((last_x, last_y)) = camera.last_pointer {
            let delta_x = mouse_x - last_x;
            let delta_y = mouse_y - last_y;
            camera.yaw += delta_x * 0.01;
            camera.pitch = (camera.pitch - delta_y * 0.01).clamp(0.1, 1.35);
        }
        camera.last_pointer = Some((mouse_x, mouse_y));
    } else {
        camera.last_pointer = None;
    }

    let (_, wheel_y) = mouse_wheel();
    if wheel_y.abs() > f32::EPSILON {
        camera.distance =
            (camera.distance - wheel_y * 4.0).clamp(CAMERA_DISTANCE_MIN, CAMERA_DISTANCE_MAX);
    }

    if is_key_down(KeyCode::Left) {
        camera.yaw -= 0.012;
    }
    if is_key_down(KeyCode::Right) {
        camera.yaw += 0.012;
    }
    if is_key_down(KeyCode::W) {
        camera.pitch = (camera.pitch + 0.01).min(1.35);
    }
    if is_key_down(KeyCode::S) {
        camera.pitch = (camera.pitch - 0.01).max(0.1);
    }
    if is_key_down(KeyCode::Q) {
        camera.distance = (camera.distance - 0.9).max(CAMERA_DISTANCE_MIN);
    }
    if is_key_down(KeyCode::E) {
        camera.distance = (camera.distance + 0.9).min(CAMERA_DISTANCE_MAX);
    }
}

fn camera_position(camera: &CameraState) -> Vec3 {
    let horizontal = camera.distance * camera.pitch.cos();
    vec3(
        horizontal * camera.yaw.cos(),
        camera.distance * camera.pitch.sin(),
        horizontal * camera.yaw.sin(),
    )
}

fn draw_saturn_ring(center: Vec3, radius: f32, color: Color) {
    let ring_color = Color { a: 0.65, ..color };
    let segments = 48;
    let mut previous = center + vec3(radius, 0.0, 0.0);

    for step in 1..=segments {
        let angle = std::f32::consts::TAU * step as f32 / segments as f32;
        let current = center + vec3(radius * angle.cos(), 0.0, radius * angle.sin() * 0.55);
        draw_line_3d(previous, current, ring_color);
        previous = current;
    }
}

fn project_2d(position: Vec3, center: Vec2, scale: f32) -> Vec2 {
    vec2(center.x + position.x * scale, center.y + position.z * scale)
}

fn project_3d_to_screen(world: Vec3, camera_position: Vec3) -> Option<Vec2> {
    let view = Mat4::look_at_rh(camera_position, vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0));
    let aspect = screen_width() / screen_height().max(1.0);
    let projection = Mat4::perspective_rh_gl(CAMERA_FOVY_DEG.to_radians(), aspect, 0.1, 2000.0);
    let clip = projection * view * world.extend(1.0);

    if clip.w <= 0.0 {
        return None;
    }

    let ndc = clip.truncate() / clip.w;
    if ndc.z < -1.0 || ndc.z > 1.0 {
        return None;
    }

    Some(vec2(
        (ndc.x + 1.0) * 0.5 * screen_width(),
        (1.0 - (ndc.y + 1.0) * 0.5) * screen_height(),
    ))
}

fn label_color(name: &str) -> Color {
    match name {
        "Sun" => GOLD,
        "Mercury" => LIGHTGRAY,
        "Venus" => Color::from_rgba(225, 204, 146, 255),
        "Earth" => SKYBLUE,
        "Mars" => Color::from_rgba(236, 145, 115, 255),
        "Jupiter" => Color::from_rgba(229, 193, 149, 255),
        "Saturn" => Color::from_rgba(238, 224, 170, 255),
        _ => WHITE,
    }
}

fn kuiper_belt_points() -> Vec<Vec3> {
    let mut points = Vec::with_capacity(KUIPER_BELT_COUNT);

    for index in 0..KUIPER_BELT_COUNT {
        let t = index as f32 / KUIPER_BELT_COUNT as f32;
        let angle = std::f32::consts::TAU * (t * 5.0).fract();
        let radius_au = KUIPER_BELT_INNER_AU
            + (KUIPER_BELT_OUTER_AU - KUIPER_BELT_INNER_AU)
                * (0.5 + 0.5 * (index as f64 * 2.399_963_2).sin());
        let y = ((index as f32 * 1.732).sin()) * 1.8;
        let orbit_radius = orbit_radius_to_world(radius_au);
        points.push(vec3(
            orbit_radius * angle.cos(),
            y,
            orbit_radius * angle.sin(),
        ));
    }

    points
}

fn asteroid_belt_points() -> Vec<Vec3> {
    let mut points = Vec::with_capacity(ASTEROID_BELT_COUNT);

    for index in 0..ASTEROID_BELT_COUNT {
        let t = index as f32 / ASTEROID_BELT_COUNT as f32;
        let angle = std::f32::consts::TAU * (t * 7.0).fract();
        let radius_au = ASTEROID_BELT_INNER_AU
            + (ASTEROID_BELT_OUTER_AU - ASTEROID_BELT_INNER_AU)
                * (0.5 + 0.5 * (index as f64 * 1.618_033_9).sin());
        let y = ((index as f32 * 2.414).sin()) * 0.7;
        let orbit_radius = orbit_radius_to_world(radius_au);
        points.push(vec3(
            orbit_radius * angle.cos(),
            y,
            orbit_radius * angle.sin(),
        ));
    }

    points
}
