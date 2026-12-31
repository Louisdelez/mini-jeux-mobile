#version 300 es
layout(location = 0) in vec2 a_coin;    // de 0 à 1
layout(location = 1) in vec4 a_place;   // coin bas gauche (pixels d'art), profondeur, genre
layout(location = 2) in vec4 a_teinte;
layout(location = 3) in vec4 a_image;   // coin et taille dans la planche de dessins (ou rayons)
uniform vec2 u_taille;
out vec2 v_q;
out vec4 v_teinte;
flat out vec4 v_image;
flat out vec2 v_plus;                   // profondeur, genre

void main() {
  v_q = a_coin * a_image.zw;
  v_teinte = a_teinte;
  v_image = a_image;
  v_plus = a_place.zw;
  gl_Position = vec4((a_place.xy + v_q) / u_taille * 2.0 - 1.0, 0.0, 1.0);
}
