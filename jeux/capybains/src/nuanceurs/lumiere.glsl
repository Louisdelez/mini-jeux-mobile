// Commun aux objets et à l'eau : lumière en aplats, ombres nettes et halos des lanternes.
precision highp float;
precision highp int;
precision highp sampler2D;

uniform vec3 u_soleil;        // direction vers la lumière
uniform sampler2D u_carte;      // profondeurs vues depuis la lumière
uniform mat4 u_vers_lumiere;
uniform vec4 u_lampes[12];    // position, force
uniform int u_nb_lampes;

layout(location = 0) out vec4 o_couleur;   // couleur de plein jour
layout(location = 1) out vec4 o_marque;    // groupe, partie et contour, lumière des lanternes, lueur

float a_l_ombre(vec3 p, vec3 n) {
  vec3 q = (u_vers_lumiere * vec4(p + n * 0.06, 1.0)).xyz * 0.5 + 0.5;
  if (any(lessThan(q, vec3(0.0))) || any(greaterThan(q, vec3(1.0)))) return 0.0;
  // Comparé à la main : la comparaison câblée des cartes graphiques n'est pas fiable partout
  // (dans le simulateur d'iPhone, tout serait à l'ombre).
  ivec2 taille = textureSize(u_carte, 0);
  float devant = texelFetch(u_carte, min(ivec2(q.xy * vec2(taille)), taille - 1), 0).r;
  return q.z - 0.0016 > devant ? 1.0 : 0.0;
}

float lanternes(vec3 p) {
  float l = 0.0;
  for (int i = 0; i < u_nb_lampes; i++) {
    vec3 d = u_lampes[i].xyz - p;
    l = max(l, u_lampes[i].w * (1.0 - smoothstep(0.35, 2.7, length(d * vec3(1.0, 0.8, 1.0)))));
  }
  return l;
}
