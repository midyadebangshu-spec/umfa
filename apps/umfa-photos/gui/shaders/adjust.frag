#version 440
// What the sliders do, while they move. The saved copy is made by `tone` and
// `sharpen` in core/src/edit.rs, which do the same sums: keep the two alike.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float light;
    float contrast;
    float colour;
    float warmth;
    float sharpness;
    vec2 texel;
};

layout(binding = 1) uniform sampler2D source;

vec3 at(vec2 where) {
    vec4 dot_ = texture(source, where);
    return dot_.rgb / max(dot_.a, 0.0039);
}

void main() {
    float cover = texture(source, qt_TexCoord0).a;
    vec3 c = at(qt_TexCoord0);
    if (sharpness != 0.0) {
        float amount = sharpness > 0.0 ? sharpness * 0.6 : sharpness * 0.2;
        vec3 around = at(qt_TexCoord0 + vec2(texel.x, 0.0)) + at(qt_TexCoord0 - vec2(texel.x, 0.0))
                    + at(qt_TexCoord0 + vec2(0.0, texel.y)) + at(qt_TexCoord0 - vec2(0.0, texel.y));
        c = clamp(c + amount * (4.0 * c - around), 0.0, 1.0);
    }
    c = clamp(c * vec3(1.0 + 0.2 * warmth, 1.0, 1.0 - 0.2 * warmth), 0.0, 1.0);
    c = pow(c, vec3(pow(2.0, -light * 0.8)));
    c = (c - 0.5) * (1.0 + 0.6 * contrast) + 0.5;
    float grey = dot(c, vec3(0.2126, 0.7152, 0.0722));
    c = clamp(mix(vec3(grey), c, 1.0 + colour), 0.0, 1.0);
    fragColor = vec4(c * cover, cover) * qt_Opacity;
}
