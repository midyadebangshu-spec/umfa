#version 440
// A drop of water lying on the deck: it magnifies what is under it, catches light
// along its top and throws a faint shadow. No outline. Compiled by the ISO build.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float margin;   // room round the drop, for its shadow
    float tone;     // 1 on light glass, 0 on dark
    vec2 size;      // of the drop and its margin, in pixels
};
layout(binding = 1) uniform sampler2D source;   // the deck's glass under the drop

// Distance to the edge of a capsule, negative inside it
float capsule(vec2 p, vec2 reach)
{
    float r = min(reach.x, reach.y);
    vec2 q = abs(p) - reach + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void main()
{
    vec2 px = qt_TexCoord0 * size;
    vec2 centre = size * 0.5;
    vec2 p = px - centre;
    vec2 reach = max(centre - margin, vec2(1.0));
    float d = capsule(p, reach);
    float inside = 1.0 - smoothstep(-0.8, 0.8, d);
    float r = min(reach.x, reach.y);
    float rim = clamp(1.0 + d / r, 0.0, 1.0);   // 0 in the middle, 1 at the edge

    // Magnified most in the middle, hardly at all at the edge; red and blue part a little
    float near_ = mix(0.80, 1.0, rim * rim);
    vec4 under = texture(source, px / size);
    vec4 red = texture(source, (centre + p * near_ * (1.0 + 0.03 * rim)) / size);
    vec4 green = texture(source, (centre + p * near_) / size);
    vec4 blue = texture(source, (centre + p * near_ * (1.0 - 0.03 * rim)) / size);
    // A look past the deck's end finds nothing: keep what is straight below instead
    vec3 plain = under.rgb / max(under.a, 0.001);
    vec3 colour = vec3(red.a > 0.98 ? red.r : plain.r,
                       green.a > 0.98 ? green.g : plain.g,
                       blue.a > 0.98 ? blue.b : plain.b);
    colour = mix(colour, vec3(1.0), mix(0.10, 0.34, tone));

    // Which way the surface faces here: away from the drop's spine
    float spine = max(reach.x - r, 0.0);
    vec2 away = vec2(p.x - clamp(p.x, -spine, spine), p.y);
    vec2 n = away / max(length(away), 0.001);
    float above = max(-n.y, 0.0), below = max(n.y, 0.0);
    // Soft light, never a line: a broad crescent on top, a fainter glow where it leaves
    colour = mix(colour, vec3(1.0), pow(rim, 2.5) * above * above * mix(0.55, 0.85, tone));
    colour = mix(colour, vec3(1.0), pow(rim, 4.0) * below * below * below * mix(0.22, 0.40, tone));
    // Thicker water at the lower edge is a shade darker
    colour *= 1.0 - 0.10 * smoothstep(0.45, 0.85, rim) * (1.0 - smoothstep(0.85, 1.0, rim)) * below;

    float shadow = 0.15 * exp(-pow(max(capsule(p - vec2(0.0, 3.0), reach), 0.0) / 4.5, 2.0));
    shadow *= smoothstep(0.5, 0.98, under.a);   // on the deck only, never past its edge
    fragColor = (vec4(colour * inside, inside) + vec4(0.0, 0.0, 0.0, shadow * (1.0 - inside))) * qt_Opacity;
}
