in vec3 v_monde;
in vec3 v_norm;
in vec3 v_coul;
in vec3 v_plus;
flat in vec4 v_marque;

void main() {
  // Une silhouette à construire : un pixel sur deux, le sol se voit au travers.
  bool fantome = v_marque.w > 0.5 && v_marque.w < 1.5;
  ivec2 p = ivec2(gl_FragCoord.xy);
  if (fantome && ((p.x + p.y) & 1) == 0) discard;
  vec3 n = normalize(v_norm);
  bool clair = v_marque.w > 2.5;                       // se voit même en pleine nuit
  o_marque = vec4(v_marque.x / 255.0, (v_marque.y * 8.0 + v_marque.z) / 255.0, lanternes(v_monde), clair ? 0.75 : v_plus.y);
  if (v_marque.w > 1.5 && !clair) {
    // Les nuages : du coton en trois tons, sans ombre portée.
    float haut = n.y * 0.62 - n.x * 0.34 + n.z * 0.10 - (1.0 - v_plus.x) * 0.55;
    vec3 c = v_coul;
    if (haut < -0.10) c *= vec3(0.86, 0.83, 0.95);
    else if (haut < 0.24) c *= vec3(0.94, 0.93, 0.99);
    o_couleur = vec4(c, 1.0);
    return;
  }
  float face = dot(n, u_soleil);
  float jour = face * 0.5 + 0.5 - (1.0 - v_plus.x) * 0.42;
  if (face > 0.0 && a_l_ombre(v_monde, n) > 0.5) jour = min(jour, 0.46);
  // Quatre aplats : les ombres tirent vers le lilas, la lumière vers la crème.
  vec3 c = v_coul;
  if (jour < 0.30) c *= vec3(0.70, 0.62, 0.78);
  else if (jour < 0.56) c *= vec3(0.86, 0.80, 0.90);
  else if (jour > 0.90) c = mix(c, vec3(1.0, 0.99, 0.93), 0.42);
  if (fantome) c = mix(c, vec3(1.0), 0.45);
  c = mix(c, vec3(1.0, 0.98, 0.92), v_plus.z);
  o_couleur = vec4(c, 1.0);
}
