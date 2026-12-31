in vec3 v_monde;
in vec2 v_local;
in float v_bord;
uniform vec3 u_fond;
uniform vec3 u_clair;
uniform float u_temps;        // avance par petits sauts
uniform float u_motif;        // 0 : eau, 1 : cœur de mousse, 2 : ciel étoilé
uniform float u_groupe;
uniform vec4 u_ondes[6];      // x, z, force, départ
uniform int u_nb_ondes;
uniform vec2 u_origine;       // coin de l'image sur la grille du monde

float hasard(vec2 p) {
  return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float coeur(vec2 p) {
  p = vec2(abs(p.x), 0.55 - p.y);
  if (p.y + p.x > 1.0) return length(p - vec2(0.25, 0.75)) - 0.35355;
  vec2 m = vec2(0.5 * max(p.x + p.y, 0.0));
  return min(length(p - vec2(0.0, 1.0)), length(p - m)) * sign(p.x - p.y);
}

void main() {
  vec2 g = floor(gl_FragCoord.xy) + u_origine;   // pixel sur la grille du monde
  vec2 p = v_monde.xz;
  float t = u_temps;
  vec3 c = u_fond;
  // Une large tache claire au milieu, au contour ondulé.
  float a = atan(v_local.y, v_local.x);
  if (v_bord < 0.62 + 0.05 * sin(a * 5.0 + t * 0.7)) c = mix(u_fond, u_clair, 0.35);
  // Vaguelettes : de petits traits horizontaux qui glissent.
  float rang = floor(g.y / 4.0);
  float decale = hasard(vec2(rang, 3.0)) * 40.0 + floor(t * (1.2 + hasard(vec2(rang, 9.0)))) * (mod(rang, 2.0) < 0.5 ? 1.0 : -1.0);
  float cel = floor((g.x + decale) / 13.0);
  float dans = mod(g.x + decale, 13.0);
  float h = hasard(vec2(cel, rang));
  if (mod(g.y, 4.0) < 0.5 && h > 0.62 && dans < 2.0 + 4.0 * h) c = mix(u_clair, vec3(1.0), 0.45);
  if (u_motif > 0.5 && u_motif < 1.5) {
    float d = coeur((v_local + 0.02 * vec2(sin(t * 0.8 + v_local.y * 5.0), cos(t * 0.7 + v_local.x * 5.0))) / 1.05);
    if (abs(abs(d + 0.13) - 0.13) < 0.045) c = vec3(0.96, 0.99, 0.88);
  }
  float lueur = 0.0;
  if (u_motif > 1.5) {
    vec2 k = floor(g / 9.0);
    float e = hasard(k);
    vec2 q = abs(mod(g, 9.0) - floor(2.0 + 5.0 * vec2(e, hasard(k + 5.0))));
    float brille = sin(t * (1.0 + e) + e * 50.0);
    if (e > 0.45 && (q.x + q.y < 0.5 || (brille > 0.3 && q.x + q.y < 1.5))) { c = vec3(1.0, 0.97, 0.78); lueur = 0.8; }
  }
  // Ronds autour des baigneurs.
  for (int i = 0; i < u_nb_ondes; i++) {
    float r = length(p - u_ondes[i].xy);
    float f = u_ondes[i].z;
    float rayon = 0.46 + 0.40 * fract(t * 0.42 + u_ondes[i].w * 0.16);
    if (abs(r - rayon) < 0.026 && f > 0.3 + 0.5 * fract(t * 0.42 + u_ondes[i].w * 0.16)) c = mix(c, vec3(1.0), 0.75);
  }
  // Écume au bord.
  if (v_bord > 0.945 + 0.018 * sin(a * 9.0 + t * 1.1)) c = mix(u_clair, vec3(1.0), 0.7);
  if (a_l_ombre(v_monde, vec3(0.0, 1.0, 0.0)) > 0.5) c *= vec3(0.86, 0.84, 0.93);
  o_couleur = vec4(c, 1.0);
  o_marque = vec4(u_groupe / 255.0, 0.0, lanternes(v_monde), lueur);
}
