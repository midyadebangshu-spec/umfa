#version 440
// Glass in the manner of Apple's: nearly clear, bending what lies behind it at the
// rim, lit along its edge, with a soft shadow. Compiled to .qsb by the ISO build.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float margin;   // room round the glass, for the shadow and for what the rim bends in
    float tone;     // 1 for light glass, 0 for dark: the theme's choice
    float cover;    // how much of that tone lies over the wallpaper
    vec2 size;      // of the glass and its margin, in pixels
    vec4 limit;     // where the wallpaper is, as left, top, right, bottom in those pixels
    float wake;     // 0 at rest, 1 with the pointer on it: brighter, and a deeper shadow
    float glow;     // how strongly the glint shows, 0 to 1
    vec2 glint;     // where it lies, in pixels of this effect
    float corner;   // radius of the corners; 0 for a capsule
    float frost;    // how far the middle is softened, in pixels
    float shade;    // how much of its shadow to draw: none where the window cannot hold it
};
layout(binding = 1) uniform sampler2D source;

// Distance to the edge of the pane, negative inside it
float capsule(vec2 p, vec2 reach)
{
    float r = corner > 0.0 ? corner : reach.y;
    vec2 q = abs(p) - reach + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void main()
{
    vec2 px = qt_TexCoord0 * size;
    vec2 p = px - size * 0.5;
    vec2 reach = size * 0.5 - margin;
    float d = capsule(p, reach);
    float inside = 1.0 - smoothstep(-0.5, 0.5, d);
    float shadow = shade * (0.13 + 0.10 * wake) * exp(-pow(max(capsule(p - vec2(0.0, 5.0), reach), 0.0) / (11.0 + 3.0 * wake), 2.0));

    vec2 out_ = normalize(vec2(capsule(p + vec2(1.0, 0.0), reach) - capsule(p - vec2(1.0, 0.0), reach),
                               capsule(p + vec2(0.0, 1.0), reach) - capsule(p - vec2(0.0, 1.0), reach)) + 1e-5);
    // 0 across the flat middle, rising to 1 at the very edge
    float rim = clamp(1.0 + d / 18.0, 0.0, 1.0);

    // Near the edge the view reaches outwards, drawing the surroundings into the rim;
    // red reaches a little further than blue, as through a thick lens
    vec2 bend = out_ * rim * rim * rim * 22.0;
    float soften = mix(frost, 1.5, rim);
    // Near the screen's edge the rim would look past the wallpaper, where there is
    // nothing, so every look is held inside it
    vec3 colour = vec3(0.0);
    for (int i = 0; i < 24; i++) {
        float turn = float(i) * 2.39996323;
        vec2 at = px + vec2(cos(turn), sin(turn)) * sqrt((float(i) + 0.5) / 24.0) * soften;
        colour.r += texture(source, clamp(at + bend * 1.10, limit.xy, limit.zw) / size).r;
        colour.g += texture(source, clamp(at + bend, limit.xy, limit.zw) / size).g;
        colour.b += texture(source, clamp(at + bend * 0.90, limit.xy, limit.zw) / size).b;
    }
    colour /= 24.0;

    float grey = dot(colour, vec3(0.2126, 0.7152, 0.0722));
    colour = clamp(mix(vec3(grey), colour, 1.4), 0.0, 1.0);
    colour = mix(colour, mix(vec3(0.05, 0.06, 0.08), vec3(1.0), tone), cover);

    // Light from the upper left catches that side of the rim and leaves by the opposite one
    float facing = abs(dot(out_, normalize(vec2(-0.45, -0.9))));
    colour = mix(colour, vec3(1.0), 0.16 * rim * rim * facing * facing);
    float line = 1.0 - smoothstep(0.0, 1.8, -d);
    colour = mix(colour, vec3(1.0), line * (0.22 + 0.73 * facing * facing * facing));

    // The pointer's: the whole pane a little brighter, and a soft glint where it is
    colour = mix(colour, vec3(1.0), mix(0.02, 0.07, tone) * wake);
    vec2 off = (px - glint) / vec2(70.0, 40.0);
    colour = mix(colour, vec3(1.0), glow * mix(0.09, 0.55, tone) * exp(-dot(off, off)));
    fragColor = (vec4(colour * inside, inside) + vec4(0.0, 0.0, 0.0, shadow * (1.0 - inside))) * qt_Opacity;
}
