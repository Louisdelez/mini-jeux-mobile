#version 300 es
// Petits dessins posés sur l'image : visages, cœurs, vapeur, étincelles.
precision highp float;
precision highp int;
in vec2 v_q;
in vec4 v_teinte;
flat in vec4 v_image;
flat in vec2 v_plus;
uniform sampler2D u_planche;
uniform sampler2D u_profondeur;
uniform vec3 u_ambiance;
out vec4 o;

void main() {
  // Caché par ce qui est devant.
  if (texelFetch(u_profondeur, ivec2(gl_FragCoord.xy), 0).r < v_plus.x) discard;
  vec2 q = floor(v_q);
  vec4 c;
  if (v_plus.y < 0.5) {                        // dessin de la planche
    c = texelFetch(u_planche, ivec2(v_image.xy + vec2(q.x, v_image.w - 1.0 - q.y)), 0);
    c.rgb *= v_teinte.rgb;
  } else {
    vec2 rayon = v_image.zw * 0.5;
    if (length((q + 0.5 - rayon) / rayon) > 1.0) discard;
    c = vec4(v_teinte.rgb, 1.0);
  }
  c.a *= v_teinte.a;
  if (c.a < 0.01) discard;
  o = vec4(c.rgb * u_ambiance * c.a, c.a);
}
