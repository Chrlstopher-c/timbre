# HRIR — fichiers de spatialisation binaurale

Le convolver HRTF lit un `.wav` **4 canaux** : `ch0=LL, ch1=LR, ch2=RL, ch3=RR`
(L/R = haut-parleur virtuel gauche/droit ; deuxième lettre = oreille). Mapping
consommé par `crates/core/src/dsp/hrtf.rs` (matrice de convolution 2×2).

## `kemar_binaural.wav`
- **Source** : `/usr/share/libmysofa/MIT_KEMAR_normal_pinna.sofa` (paquet `libmysofa`).
  Base MIT KEMAR (Bill Gardner & Keith Martin, MIT Media Lab), domaine public.
- **Extraction** : HRIR aux positions ±30° azimut / 0° élévation (placement stéréo
  standard), via `mysofa2json` puis assemblage des 4 canaux (LL/LR/RL/RR).
- **Format** : PCM16, 44.1 kHz, 4 canaux, 512 taps. Le convolver PipeWire rééchantillonne
  l'IR au taux du graphe (48 kHz) au chargement.

Pour ajouter un set : produire un `.wav` 4 canaux au même mapping, le déposer ici,
et l'exposer comme preset dans `ui/src/components/HRTFPanel.tsx` (le daemon résout
les chemins relatifs sous ce dossier).
