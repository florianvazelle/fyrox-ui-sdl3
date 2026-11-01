#version 450
#pragma shader_stage(vertex)
#pragma optimize(on)

layout(location = 0) in vec2 aPos;
layout(location = 1) in vec2 aUV;
layout(location = 2) in vec4 aColor;

layout(set = 1, binding = 0) uniform Transform {
  mat4 uProj;
  // Widget visual transform (2D affine), applied to local-space vertices.
  mat3 uWorld;
};

out gl_PerVertex { vec4 gl_Position; };

layout(location = 0) out vec2 UV;
layout(location = 1) out vec4 Color;
// Untransformed vertex position, used to evaluate gradients in the widget's
// local space.
layout(location = 2) out vec2 LocalPos;

void main() {
  Color = aColor;
  UV = aUV;
  LocalPos = aPos;
  vec3 world = uWorld * vec3(aPos, 1.0);
  gl_Position = uProj * vec4(world.xy, 0.0, 1.0);
}
