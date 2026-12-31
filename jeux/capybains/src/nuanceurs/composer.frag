#version 300 es
// Assemble l'image : ciel en bandes tramées, contours, puis couleurs de l'heure et des lanternes.
precision highp float;
precision highp int;
uniform sampler2D u_couleur;
uniform sampler2D u_marque;
uniform sampler2D u_profondeur;
uniform vec3 u_haut;
uniform vec3 u_bas;
uniform vec3 u_ambiance;      // teinte de l'heure
uniform float u_nuit;
uniform float u_temps;
uniform vec2 u_origine;
uniform vec2 u_taille;
uniform bool u_fond;          // sans ciel, le vide reste transparent (portraits de l'album)
out vec4 o;

const float TRAME[16] = float[16](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);

float hasard(vec2 p) {
  return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

// Motif de points réguliers entre 0 et 1, accroché à la grille du monde.
float trame(vec2 g) {
  ivec2 i = ivec2(mod(g, 4.0));
  return (TRAME[i.y * 4 + i.x] + 0.5) / 16.0;
}

vec3 ciel(vec2 g, float y) {
  // Sept bandes, dont les bords se mélangent en damier.
  float k = clamp(y, 0.0, 1.0) * 7.0;
  float bande = floor(k + (trame(g) - 0.5) * 0.85 + 0.5);
  vec3 c = mix(u_bas, u_haut, clamp(bande / 7.0, 0.0, 1.0));
  if (u_nuit > 0.25) {
    vec2 q = g - floor(vec2(0.0, u_origine.y * 0.75));   // les étoiles défilent plus lentement
    vec2 cel = floor(q / 14.0);
    float h = hasard(cel);
    vec2 d = abs(mod(q, 14.0) - floor(2.0 + 10.0 * vec2(hasard(cel + 7.0), hasard(cel + 13.0))));
    float brille = sin(u_temps * (0.7 + h) + h * 40.0);
    bool etoile = d.x + d.y < 0.5 || (h > 0.88 && brille > 0.0 && d.x + d.y < 1.5);
    if (h > 0.55 && etoile) c = mix(c, vec3(1.0, 0.97, 0.86), smoothstep(0.25, 0.9, u_nuit) * (0.65 + 0.35 * brille));
  }
  return c;
}

void main() {
  ivec2 p = ivec2(gl_FragCoord.xy);
  vec2 g = floor(gl_FragCoord.xy) + u_origine;
  vec4 m = texelFetch(u_marque, p, 0);
  float groupe = m.r;
  float z = texelFetch(u_profondeur, p, 0).r;
  bool vide = groupe == 0.0;
  vec3 c = vide ? ciel(g, gl_FragCoord.y / u_taille.y) : texelFetch(u_couleur, p, 0).rgb;
  vec2 feu = m.ba;                                     // lanternes, lueur propre

  // Contours : le pixel juste derrière une silhouette prend la couleur foncée de celle-ci.
  int marques = int(m.g * 255.0 + 0.5);
  int partie = marques >> 3;
  ivec2 limite = ivec2(u_taille) - 1;
  float avant = z;
  bool trait = false;
  bool pli = false;
  for (int i = 0; i < 4; i++) {
    ivec2 q = clamp(p + ivec2(i == 0 ? 1 : i == 1 ? -1 : 0, i == 2 ? 1 : i == 3 ? -1 : 0), ivec2(0), limite);
    vec4 n = texelFetch(u_marque, q, 0);
    float zn = texelFetch(u_profondeur, q, 0).r;
    int mn = int(n.g * 255.0 + 0.5);
    int contour = mn & 7;
    if (n.r != groupe && n.r > 0.0) {
      if (contour > 0 && zn < z - 0.0006 && zn < avant) {
        vec3 k = texelFetch(u_couleur, q, 0).rgb;
        if (contour == 1) c = k * vec3(0.80, 0.76, 0.88);                                    // léger
        else if (contour == 2) c = mix(k * vec3(0.58, 0.46, 0.60), vec3(0.42, 0.31, 0.42), 0.45);  // net
        else c = vec3(1.0, 1.0, 0.96);                                                       // choisi, à construire
        feu = max(n.ba, vec2(0.0, contour == 3 ? 0.7 : 0.0));
        avant = zn;
        trait = true;
        vide = false;
      }
    } else if (n.r == groupe && groupe > 0.0 && (mn >> 3) != partie && zn < z - 0.0011) {
      pli = true;                                      // la tête devant le corps, une patte…
    }
  }
  if (pli && !trait) c *= vec3(0.80, 0.72, 0.80);

  if (!vide) {
    // La nuit teinte tout, sauf ce que les lanternes éclairent (trois paliers, bords tramés).
    vec3 sombre = c * u_ambiance;
    float l = feu.x * u_nuit;
    l = floor(l * 3.0 + trame(g) * 0.9) / 3.0;
    vec3 chaud = c * mix(vec3(1.0), vec3(1.10, 0.97, 0.80), u_nuit);
    c = mix(sombre, chaud, clamp(max(l * 0.92, feu.y), 0.0, 1.0));
  }
  o = vide && !u_fond ? vec4(0.0) : vec4(c, 1.0);
}
