#version 450
#pragma shader_stage(fragment)
#pragma optimize(on)

#define MAX_GRADIENT_POINTS 16

#define BRUSH_SOLID 0
#define BRUSH_LINEAR 1
#define BRUSH_RADIAL 2

layout(location = 0) out vec4 fColor;

layout(set = 2, binding = 0) uniform sampler2D sTexture;
layout(set = 3, binding = 0) uniform WidgetData {
  vec4 solidColor;
  vec4 gradientColors[MAX_GRADIENT_POINTS];
  // Stops are packed four per vec4 to avoid std140 array padding.
  vec4 gradientStops[MAX_GRADIENT_POINTS / 4];
  // xy: gradient origin (linear start / radial center), zw: linear gradient
  // end.
  vec4 gradientPoints;
  // xy: bounds min, zw: bounds max (widget local space).
  vec4 bounds;
  float opacity;
  int brushType;
  int gradientPointCount;
  int isFontTexture;
};

layout(location = 0) in vec2 UV;
layout(location = 1) in vec4 Color;
layout(location = 2) in vec2 LocalPos;

float stopAt(int i) { return gradientStops[i / 4][i % 4]; }

float projectPoint(vec2 a, vec2 b, vec2 p) {
  vec2 ab = b - a;
  float len = dot(ab, ab);
  return len > 0.0 ? clamp(dot(p - a, ab) / len, 0.0, 1.0) : 0.0;
}

vec4 gradientColor(float t) {
  int count = min(gradientPointCount, MAX_GRADIENT_POINTS);
  if (count <= 0) {
    return vec4(1.0);
  }

  int current = 0;
  for (int i = 0; i < MAX_GRADIENT_POINTS; ++i) {
    if (i >= count) {
      break;
    }
    if (t > stopAt(i)) {
      current = i;
    }
  }

  int next = min(current + 1, count - 1);
  float delta = stopAt(next) - stopAt(current);
  float factor =
      delta > 0.0 ? clamp((t - stopAt(current)) / delta, 0.0, 1.0) : 0.0;
  return mix(gradientColors[current], gradientColors[next], factor);
}

void main() {
  vec4 color;

  if (brushType == BRUSH_SOLID) {
    color = solidColor;
  } else {
    vec2 size = max(bounds.zw - bounds.xy, vec2(1e-5));
    vec2 p = (LocalPos - bounds.xy) / size;

    float t = 0.0;
    if (brushType == BRUSH_LINEAR) {
      t = projectPoint(gradientPoints.xy, gradientPoints.zw, p);
    } else if (brushType == BRUSH_RADIAL) {
      t = clamp(length(p - gradientPoints.xy), 0.0, 1.0);
    }
    color = gradientColor(t);
  }

  vec4 texel = texture(sTexture, UV);
  if (isFontTexture != 0) {
    // Font atlas pages are single channel (R8) coverage masks.
    color.a *= texel.r;
  } else {
    color *= texel;
  }

  color.a *= opacity;
  fColor = color * Color; // modulate with vertex color (selection, etc.)
}
