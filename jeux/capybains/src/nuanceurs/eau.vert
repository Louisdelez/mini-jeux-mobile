#version 300 es
layout(location = 0) in vec4 a_eau;   // position, proximité du bord
uniform mat4 u_vue;
uniform vec4 u_l0;
uniform vec4 u_l1;
uniform vec4 u_l2;
out vec3 v_monde;
out vec2 v_local;
out float v_bord;

void main() {
  vec4 p = vec4(a_eau.xyz, 1.0);
  v_monde = vec3(dot(u_l0, p), dot(u_l1, p), dot(u_l2, p));
  v_local = a_eau.xz;
  v_bord = a_eau.w;
  gl_Position = u_vue * vec4(v_monde, 1.0);
}
