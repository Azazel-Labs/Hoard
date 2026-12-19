struct Globals { view_proj: mat4x4<f32>, light_dir: vec4<f32>, eye: vec4<f32> };
// flags: x = has a texture, y = alpha cut-off (0 for none), z = blended, w = which part of a surface this draw is
// (0 all of it; of glass, 1 what lets no light through, 2 what does; of a see-through surface, 3 what isn't solid).
// glass: x = transmission (0 to 1), y = roughness, z = metalness (both times the metallic-roughness texture),
// w = how strongly the normal map bends the surface (0 when it has none).
// finish: x = how much what isn't metal reflects (0.5 is the usual 4%), y = how much of the occlusion in the
// metallic-roughness texture's red shows, z = how solid the surface is to light coming through it, w = the size of
// the checker's squares, for a surface whose material nobody knows (0 for none).
// through: the color of light coming through (a leaf). glow: light given off, times the glow map. Only a material with a
// `Finish` has any of these, but for the glow of one that's black without it.
struct Material {
    color: vec4<f32>,
    flags: vec4<f32>,
    glass: vec4<f32>,
    finish: vec4<f32>,
    through: vec4<f32>,
    glow: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var<uniform> m: Material;
@group(1) @binding(1) var tex: texture_2d<f32>;
@group(1) @binding(2) var samp: sampler;
@group(1) @binding(3) var mr_tex: texture_2d<f32>;
@group(1) @binding(4) var normal_tex: texture_2d<f32>;
@group(1) @binding(5) var mr_samp: sampler;
@group(1) @binding(6) var normal_samp: sampler;
@group(1) @binding(7) var glow_tex: texture_2d<f32>;

// Each texture has its own coordinates (its own set and KHR_texture_transform, applied when the model was baked).
// color: the vertex's own color (glTF's COLOR_0), linear; its alpha is 1 on a solid (OPAQUE) surface.
struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) n: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) world: vec3<f32>,
    @location(3) uv_mr: vec2<f32>,
    @location(4) uv_normal: vec2<f32>,
    @location(5) color: vec4<f32>,
};

@vertex
fn vs(
    @location(0) p: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv_mr: vec2<f32>,
    @location(4) uv_normal: vec2<f32>,
    @location(5) color: vec4<f32>,
) -> VOut {
    var o: VOut;
    o.pos = g.view_proj * vec4<f32>(p, 1.0);
    o.n = n;
    o.uv = uv;
    o.world = p;
    o.uv_mr = uv_mr;
    o.uv_normal = uv_normal;
    o.color = color;
    return o;
}

// Khronos PBR Neutral, the browser viewer's tone mapping: colors stay as painted, highlights roll off.
fn neutral(v: vec3<f32>) -> vec3<f32> {
    let start = 0.76;
    let x = min(v.r, min(v.g, v.b));
    let offset = select(0.04, x - 6.25 * x * x, x < 0.08);
    var c = v - offset;
    let peak = max(c.r, max(c.g, c.b));
    if (peak < start) { return c; }
    let d = 1.0 - start;
    let new_peak = 1.0 - d * d / (peak + d - start);
    c = c * (new_peak / peak);
    let k = 1.0 - 1.0 / (0.15 * (peak - new_peak) + 1.0);
    return mix(c, vec3<f32>(new_peak), k);
}

// The surface's normal bent by its normal map. The map's directions (right along the texture, and up it) are found
// from how the texture's coordinates change across the pixel, as the browser's viewer does for a model that brings
// no tangents of its own, so nothing has to be worked out per vertex. glTF's maps have green toward the top of the
// image, which is toward smaller v.
fn bumped(n: vec3<f32>, world: vec3<f32>, uv: vec2<f32>, scale: f32) -> vec3<f32> {
    let dp1 = dpdx(world);
    let dp2 = dpdy(world);
    let duv1 = dpdx(uv);
    let duv2 = dpdy(uv);
    let sampled = textureSample(normal_tex, normal_samp, uv).xyz * 2.0 - 1.0;
    let dp2perp = cross(dp2, n);
    let dp1perp = cross(n, dp1);
    let t = dp2perp * duv1.x + dp1perp * duv2.x;
    let b = dp2perp * duv1.y + dp1perp * duv2.y;
    let longest = max(dot(t, t), dot(b, b));
    if (longest < 1e-20) { return n; }
    // Negative: the pixel rows run down the screen, which turns the frame the derivatives give inside out.
    let k = -inverseSqrt(longest);
    let tangent = vec3<f32>(sampled.x * scale, -sampled.y * scale, sampled.z);
    let bent = normalize(t * k * tangent.x + b * k * tangent.y + n * tangent.z);
    return select(n, bent, all(bent == bent));
}

// Unreal's default material, roughly: two grays in squares the size of `cell`, in the model's own space (so a model
// without texture coordinates shows it too), and finer lines a quarter of one apart.
fn checker(p: vec3<f32>, n: vec3<f32>, cell: f32) -> vec3<f32> {
    let q = p / cell;
    let c = vec3<i32>(floor(q));
    let odd = ((c.x + c.y + c.z) & 1) == 1;
    // The lines run across whichever two axes the surface faces least.
    let a = abs(n);
    var uv = q.xy;
    if (a.x >= a.y && a.x >= a.z) { uv = q.yz; } else if (a.y >= a.z) { uv = q.xz; }
    let fine = uv * 4.0;
    let width = max(fwidth(fine), vec2<f32>(1e-4));
    let off = abs(fract(fine + 0.5) - 0.5) / width;
    let line = 1.0 - clamp(min(off.x, off.y), 0.0, 1.0);
    return vec3<f32>(mix(select(0.42, 0.2, odd), 0.7, 0.6 * line));
}

@fragment
fn fs(i: VOut) -> @location(0) vec4<f32> {
    // Which way the triangle seen here faces the camera, from its own shape rather than the order of its corners: hair
    // cards and leaves are often wound either way at random, and so half came out lit from behind (flat gray).
    let across = cross(dpdx(i.world), dpdy(i.world));
    let toward = select(-across, across, dot(across, g.eye.xyz - i.world) >= 0.0);
    let sampled = textureSample(tex, samp, i.uv);
    let mr = textureSample(mr_tex, mr_samp, i.uv_mr);
    let glow = m.glow.rgb * textureSample(glow_tex, samp, i.uv).rgb;
    // The material's color times its texture times the color painted on the vertices (glTF's COLOR_0, white where
    // there's none), all linear.
    var base = m.color * i.color * select(vec4<f32>(1.0), sampled, m.flags.x > 0.5);
    if (m.finish.w > 0.0) { base = vec4<f32>(checker(i.world, normalize(i.n), m.finish.w), 1.0); }
    if (m.flags.y > 0.0 && base.a < m.flags.y) { discard; }
    // The see-through part of a surface whose solid part was drawn already.
    if (m.flags.w == 3.0 && base.a >= 0.98) { discard; }
    let metal = clamp(m.glass.z * mr.b, 0.0, 1.0);
    // Metal lets no light through, whatever the transmission says (a lantern's brass and glass can share one
    // material and one texture).
    let t = m.glass.x * (1.0 - metal);
    let glassy = t > 0.05;
    if ((m.flags.w == 1.0 && glassy) || (m.flags.w == 2.0 && !glassy)) { discard; }
    // Both sides of a face are drawn; the side seen lights as if it faced the camera.
    let flat = normalize(select(-i.n, i.n, dot(i.n, toward) >= 0.0));
    let n = select(flat, bumped(flat, i.world, i.uv_normal, m.glass.w), m.glass.w != 0.0);
    let key = max(dot(n, g.light_dir.xyz), 0.0);
    // A soft room, bright overhead and darker toward the floor so no side goes black (the browser's environment
    // light), plus the key light.
    let room = mix(0.5, 0.95, 0.5 + 0.5 * n.y);
    // Every surface also reflects a little of that room, more at a glancing angle and the glossier it is, and shows
    // the key light's highlight: what gives a dark surface (black plastic, a tire) its shape, where light scattered
    // off its color alone comes to nearly nothing. As glTF's model has it, what isn't metal reflects 4% head on, in
    // white; metal scatters no light of its own color but reflects it all, tinted by that color (brass reads gold,
    // copper red). The light is the same relative to the camera in every view, so each view of a strip is lit alike.
    let to_eye = normalize(g.eye.xyz - i.world);
    let rough = clamp(m.glass.y * mr.g, 0.08, 1.0);
    let nv = max(dot(n, to_eye), 0.0);
    let f0 = mix(vec3<f32>(0.08 * m.finish.x), base.rgb, metal);
    // Something that reflects next to nothing face on doesn't at its edges either.
    let f90 = mix(min(4.0 * m.finish.x, 1.0), 1.0, metal);
    let fresnel = f0 + (max(vec3<f32>((1.0 - rough) * f90), f0) - f0) * pow(1.0 - nv, 5.0);
    let r = reflect(-to_eye, n);
    let seen = mix(0.5, 0.95, 0.5 + 0.5 * r.y);
    let mid = normalize(to_eye + g.light_dir.xyz);
    let power = 2.0 / (rough * rough * rough * rough) - 2.0;
    let highlight = pow(max(dot(n, mid), 0.0), max(power, 1.0)) * (power + 8.0) / 8.0 * key;
    let open = mix(1.0, mr.r, m.finish.y);
    let sheen = fresnel * (seen * open + 0.6 * min(highlight, 16.0));
    // Light coming through is half as strong as light off the surface, and there on the side facing away as well.
    let facing = max(dot(n, mid), 0.0);
    let through = m.through.rgb * open * (room + 0.3 * mix(1.0, facing, m.finish.z));
    var rgb = neutral(
        base.rgb * (1.0 - metal) * (room * open + 0.6 * key) * (1.0 - fresnel) + sheen + through + glow
    );
    var a = select(1.0, base.a, m.flags.z > 0.5);
    // Glass: light passes through, so the surface shows what's behind it, as much as its color lets through (dark
    // glass hides more, as the browser's viewer tints what's behind by it) and less the rougher (frosted) it is.
    // What gives it away is the edge, where it reflects (Fresnel), and the key light's highlight. No refraction: at
    // thumbnail size, this reads as glass.
    if (glassy) {
        let rough = clamp(m.glass.y * mr.g, 0.0, 1.0);
        let v = normalize(g.eye.xyz - i.world);
        let fresnel = 0.04 + 0.96 * pow(1.0 - abs(dot(n, v)), 5.0);
        let h = normalize(v + g.light_dir.xyz);
        let shine = pow(max(dot(n, h), 0.0), mix(256.0, 8.0, rough)) * (1.0 - 0.8 * rough);
        let through = max(base.r, max(base.g, base.b)) * (1.0 - smoothstep(0.3, 0.9, rough));
        let solid = clamp(1.0 - 0.85 * through + fresnel + shine, 0.0, 1.0);
        a = mix(a, solid * base.a, t);
        rgb = mix(rgb, vec3<f32>(1.0), clamp(shine * t, 0.0, 1.0));
    }
    // Premultiplied, so blended surfaces and antialiased edges composite right; undone on readback.
    return vec4<f32>(rgb * a, a);
}
