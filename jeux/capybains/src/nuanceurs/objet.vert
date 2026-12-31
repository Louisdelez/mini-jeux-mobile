#version 300 es
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec4 a_norm;    // normale, lueur
layout(location = 2) in vec4 a_coul;    // couleur, creux
layout(location = 3) in vec4 a_l0;      // pose de l'objet, par lignes
layout(location = 4) in vec4 a_l1;
layout(location = 5) in vec4 a_l2;
layout(location = 6) in vec4 a_teinte;  // couleur multipliée, éclat ajouté
layout(location = 7) in vec4 a_marque;  // groupe, partie, contour, fantôme
uniform mat4 u_vue;
out vec3 v_monde;
out vec3 v_norm;
out vec3 v_coul;
out vec3 v_plus;                        // creux, lueur, éclat
flat out vec4 v_marque;

void main() {
  vec4 p = vec4(a_pos, 1.0);
  v_monde = vec3(dot(a_l0, p), dot(a_l1, p), dot(a_l2, p));
  v_norm = vec3(dot(a_l0.xyz, a_norm.xyz), dot(a_l1.xyz, a_norm.xyz), dot(a_l2.xyz, a_norm.xyz));
  v_coul = a_coul.rgb * a_teinte.rgb;
  v_plus = vec3(a_coul.a, a_norm.w, a_teinte.a);
  v_marque = a_marque;
  gl_Position = u_vue * vec4(v_monde, 1.0);
}
