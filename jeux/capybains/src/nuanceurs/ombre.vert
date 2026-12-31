#version 300 es
layout(location = 0) in vec3 a_pos;
layout(location = 3) in vec4 a_l0;
layout(location = 4) in vec4 a_l1;
layout(location = 5) in vec4 a_l2;
uniform mat4 u_vers_lumiere;

void main() {
  vec4 p = vec4(a_pos, 1.0);
  gl_Position = u_vers_lumiere * vec4(dot(a_l0, p), dot(a_l1, p), dot(a_l2, p), 1.0);
}
