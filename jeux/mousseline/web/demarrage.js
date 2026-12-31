// Démarrage du jeu : chargement du WebAssembly et du service worker.
// Dans un fichier à part (pas dans la page) : la page peut être servie avec une politique de
// sécurité stricte, sans script en ligne.
import init from './pkg/mousseline.js';
init().catch((e) => {
  console.error(e);
  document.getElementById('chargement').textContent = 'Impossible de charger le jeu. Vérifie ta connexion, puis recharge la page.';
});
if ('serviceWorker' in navigator) {
  window.addEventListener('load', () => navigator.serviceWorker.register('./sw.js').catch(() => {}));
}
// Empêche le zoom par pincement / double-tap sur iOS.
document.addEventListener('gesturestart', (e) => e.preventDefault());
document.addEventListener('dblclick', (e) => e.preventDefault());
