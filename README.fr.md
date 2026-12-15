# ovia-inc-acoustic-exposure-check

Un auto-test défensif qui mesure la part d'un enregistrement de frappe
qu'un auditeur pourrait reconstituer. L'outil reçoit deux fichiers
WAV, un enregistrement d'enrôlement et un enregistrement de test,
réalisés par la même personne sur le même clavier, puis indique
combien de frappes de l'enregistrement de test correspondent à des
touches enrôlées avec confiance, combien restent inconnues, et quoi
changer pour que le prochain enregistrement en révèle moins.

Créé par Ovia Inc.

## Portée défensive

L'outil mesure des enregistrements qu'une personne a faits de sa
propre frappe, sur son propre clavier, pour sa propre vigilance.
L'outil fonctionne hors ligne sur des fichiers audio fournis par
l'utilisateur. L'outil ne propose ni mode microphone en direct, ni
capture en arrière-plan, ni fonction de surveillance, par conception.
Contexte de recherche : depuis 2023, des classifieurs par
apprentissage profond reconstituent les frappes de portables à partir
d'enregistrements de téléphone et d'appels avec une précision élevée,
donc la défense honnête commence par connaître le niveau d'exposition
d'une installation donnée.

## Pourquoi un maillage Rust et Python

Ligne de réutilisation : Rust couvre la capture et l'extraction de
caractéristiques parce que la charte attribue à Rust le binaire unique
et autonome, la vitesse et le vérificateur le plus strict au moment de
la compilation. Python couvre le classifieur et le rapport parce que
la charte attribue à Python les modèles et l'orchestration. Le
maillage réutilise le patron des vérificateurs de sécurité OVIA :
enrôler, mesurer, verdict, atténuation. Le typage strict de Rust
élimine des classes entières d'erreurs avant l'exécution du binaire,
et le côté Python reste assez petit pour se lire d'un coup d'œil.

## Fonctionnement du test

1. Enrôlement. L'utilisateur enregistre un court fichier WAV en tapant
   une séquence de touches connue sur le clavier testé, et transmet
   cette séquence avec l'enregistrement. Le binaire Rust segmente les
   événements de frappe par énergie de trame et extrait des
   caractéristiques spectrales par événement : fréquence dominante,
   centroïde spectral, taux de passage par zéro, durée et énergie. Le
   côté Python moyenne les événements enrôlés en un profil par touche.
2. Test. L'utilisateur enregistre un second fichier WAV de frappe sur
   le même clavier. Le binaire Rust extrait les mêmes caractéristiques
   par frappe.
3. Correspondance. Chaque frappe de test est comparée à tous les
   profils enrôlés dans l'espace des fréquences logarithmiques. Une
   frappe compte comme reconstituée quand le profil le plus proche se
   situe dans la tolérance et nettement devant le second. Tout le
   reste demeure inconnu.
4. Rapport. Le rapport indique le nombre de frappes, le nombre
   reconstitué avec confiance, le nombre inconnu, le texte reconstitué
   avec un ? là où une frappe est restée inconnue, une note
   d'exposition et les mesures d'atténuation standard.

## Compilation et exécution

```sh
cargo build --release
python3 python/make_fixtures.py /tmp/fixtures
KEYS=$(python3 -c "import json;print(''.join(json.load(open('/tmp/fixtures/ground_truth.json'))['enrol_keys']))")
python3 python/exposure_check.py \
  --enrol /tmp/fixtures/enrol.wav \
  --enrol-keys "$KEYS" \
  --test /tmp/fixtures/test.wav \
  --out /tmp/fixtures/report.json
```

Le générateur de jeux d'essai synthétise des clics de frappe à une
fréquence distincte par touche, donc toute la chaîne fonctionne et se
teste sans aucun enregistrement réel. En usage réel, les deux fichiers
synthétiques sont remplacés par deux enregistrements de la frappe de
l'utilisateur sur le clavier testé, avec la séquence d'enrôlement
tapée dans le même ordre que l'enregistrement.

Le binaire Rust fonctionne aussi seul :

```sh
target/release/acoustic-exposure-check features enregistrement.wav
```

## Note d'exposition

- Pass : peu de frappes reconstituées dans ces conditions. Conserver
  les habitudes qui ont produit ce résultat.
- Fix : une part significative des frappes est revenue. Appliquer les
  mesures d'atténuation et mesurer à nouveau.
- Kill : l'enregistrement livre la frappe. L'habitude doit changer
  avant le prochain appel ou enregistrement sensible.

## Mesures d'atténuation du rapport

- Utiliser un gestionnaire de mots de passe avec remplissage
  automatique, ou des clés d'accès, pour ne jamais taper de secrets à
  portée d'un microphone.
- Couper le microphone pendant la saisie d'identifiants lors d'appels
  et de réunions enregistrées.
- Traiter les enregistrements de bureau et les partages d'écran comme
  sensibles : une frappe audible dans un enregistrement est une frappe
  qu'un auditeur peut étudier.
- Préférer des claviers plus silencieux et tenir téléphones et
  enregistreurs loin du clavier pendant les tâches sensibles.

## Tests

```sh
cargo test --release
python3 -m unittest discover -s python/tests -v
```

Les tests Rust couvrent la segmentation, la précision de la fréquence
dominante, le traitement du silence et l'aller-retour WAV sur des
signaux synthétisés. Les tests Python construisent des jeux d'essai
synthétiques et couvrent les comptes de segmentation de bout en bout,
la précision de correspondance sur les touches enrôlées, le chemin
inconnu pour une touche non enrôlée, ainsi que la forme et la note du
rapport.

## Limites de la v0

- Les caractéristiques sont de simples résumés spectraux, pas un
  classifieur neuronal entraîné. Les claviers réels varient selon la
  position des touches, la force de frappe et l'acoustique de la
  pièce, donc la reconstitution réelle différera des jeux d'essai
  synthétiques, le plus souvent à la baisse.
- Les enregistrements d'enrôlement et de test doivent provenir du même
  clavier dans des conditions semblables. Un profil enrôlé sur un
  clavier dit peu de chose sur un autre.
- Entrée WAV seulement, PCM 16 bits, mono ou stéréo.
- La note guide la personne qui a fait les enregistrements, sans
  certifier une installation quelconque.

## Structure

- `src/` extracteur de caractéristiques Rust, un seul binaire, aucune
  dépendance.
- `python/exposure_check.py` classifieur, correspondance et rapport.
- `python/make_fixtures.py` générateur de jeux d'essai synthétiques.
- `python/tests/` tests de la chaîne complète.

English : [README.md](README.md). Español : [README.es.md](README.es.md).
