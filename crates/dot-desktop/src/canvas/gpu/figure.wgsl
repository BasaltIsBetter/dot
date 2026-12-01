const RING: f32 = 0.0;
const DISC: f32 = 1.0;
const SEGMENT: f32 = 2.0;
const PI: f32 = 3.14159265;
const TAU: f32 = 6.28318531;
const SMALLEST_LENGTH: f32 = 0.000001;

struct Shaded {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) form: vec4<f32>,
    @location(2) extent: vec4<f32>,
}

@vertex
fn vertex_main(
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) form: vec4<f32>,
    @location(3) extent: vec4<f32>,
) -> Shaded {
    var shaded: Shaded;
    shaded.position = vec4<f32>(position, 0.0, 1.0);
    shaded.color = color;
    shaded.form = form;
    shaded.extent = extent;
    return shaded;
}

fn covered(distance: f32) -> f32 {
    return clamp(0.5 - distance, 0.0, 1.0);
}

fn ring(point: vec2<f32>, form: vec4<f32>, extent: vec4<f32>) -> f32 {
    let offset = point - form.yz;
    var coverage = covered(abs(length(offset) - form.w) - extent.x);
    let angle = atan2(offset.y, offset.x);
    if extent.z < PI {
        let turn = angle - extent.y;
        let wrapped = turn - TAU * round(turn / TAU);
        coverage *= covered((abs(wrapped) - extent.z) * form.w);
    }
    if extent.w > 0.0 {
        let along = (angle + PI) * form.w;
        let period = 2.0 * extent.w;
        let phase = along - period * floor(along / period);
        coverage *= clamp(min(phase, extent.w - phase) + 0.5, 0.0, 1.0);
    }
    return coverage;
}

fn segment(point: vec2<f32>, form: vec4<f32>, extent: vec4<f32>) -> f32 {
    let from_start = point - form.yz;
    let along = extent.xy - form.yz;
    let share = clamp(dot(from_start, along) / max(dot(along, along), SMALLEST_LENGTH), 0.0, 1.0);
    return covered(length(from_start - along * share) - form.w);
}

fn plate(point: vec2<f32>, form: vec4<f32>, extent: vec4<f32>) -> f32 {
    let across = max(form.y - point.x, point.x - form.w);
    let down = max(form.z - point.y, point.y - extent.x);
    return covered(max(across, down));
}

@fragment
fn fragment_main(shaded: Shaded) -> @location(0) vec4<f32> {
    let point = shaded.position.xy;
    let kind = shaded.form.x;
    var coverage: f32;
    if kind == RING {
        coverage = ring(point, shaded.form, shaded.extent);
    } else if kind == DISC {
        coverage = covered(length(point - shaded.form.yz) - shaded.form.w);
    } else if kind == SEGMENT {
        coverage = segment(point, shaded.form, shaded.extent);
    } else {
        coverage = plate(point, shaded.form, shaded.extent);
    }
    return vec4<f32>(shaded.color.rgb, shaded.color.a * coverage);
}
