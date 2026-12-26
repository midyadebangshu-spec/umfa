#version 440
// A picture with round corners. Qt 6.4 has nothing built in for that.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 size;
    float radius;
};
layout(binding = 1) uniform sampler2D source;

void main()
{
    // How far this point lies outside the rounded square: negative is inside
    vec2 away = abs(qt_TexCoord0 * size - size * 0.5) - (size * 0.5 - vec2(radius));
    float outside = length(max(away, 0.0)) + min(max(away.x, away.y), 0.0) - radius;
    fragColor = texture(source, qt_TexCoord0) * (1.0 - smoothstep(-0.5, 0.5, outside)) * qt_Opacity;
}
