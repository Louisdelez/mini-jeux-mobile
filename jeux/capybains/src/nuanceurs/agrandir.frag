#version 300 es
// Agrandit la petite image : pixels carrés et nets, quel que soit le zoom.
precision highp float;
uniform sampler2D u_image;
uniform vec2 u_reste;
uniform float u_facteur;      // pixels de l'écran par pixel d'art
out vec4 o;

void main() {
  vec2 p = gl_FragCoord.xy / u_facteur + u_reste;
  // Le passage d'un pixel d'art au suivant tient sur un seul pixel de l'écran.
  vec2 bord = floor(p + 0.5);
  vec2 uv = bord + clamp((p - bord) * u_facteur, -0.5, 0.5);
  o = vec4(texture(u_image, uv / vec2(textureSize(u_image, 0))).rgb, 1.0);
}
