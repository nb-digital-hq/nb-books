<!--
  @component
  El narrador junto al libro abierto: sabe por dónde va la frase, venga de la voz en
  vivo o de un audio preparado, y se lo da a `Narrador`.

  Contrato: docs/architecture/voice-services.md.
-->
<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import { narrador } from '$lib/voz';
  import type { ReproductorDePreparado } from '$lib/voz/reproductor.svelte';

  import { tintasDePortada } from '../librero/color';
  import type { Escenario } from './aspecto';
  import Narrador from './Narrador.svelte';

  interface Props {
    escenario: Escenario;
    editionId: string;
    audio: ReproductorDePreparado | null;
    /** Lo que se está diciendo. */
    frase: string;
  }

  let { escenario, editionId, audio, frase }: Props = $props();

  let libro = $state<[string, string] | undefined>();
  $effect(() => {
    let vigente = true;
    const url = urlPortada('libro', editionId, 96, versionDePortada(editionId));
    void tintasDePortada(url).then((t) => {
      if (vigente) libro = t ? [t.fondo, t.segundo] : undefined;
    });
    return () => {
      vigente = false;
    };
  });

  const enVivo = $derived(narrador.estado.estado !== 'parada');
  const marca = $derived(audio?.preparado?.marks[audio.marca]);

  /** Solo cuando se sabe de verdad: si no, `Narrador` lo calcula por lo que dura. */
  const avance = $derived.by(() => {
    if (enVivo) {
      const m = narrador.estado.marca;
      return narrador.declaracion.marcaPorPalabra && m && frase ? m.hasta / frase.length : null;
    }
    if (!marca || !audio) return null;
    return (audio.segundo * 1000 - marca.startMs) / Math.max(1, marca.endMs - marca.startMs);
  });
</script>

<Narrador
  {escenario}
  {frase}
  {avance}
  {libro}
  sonando={enVivo ? narrador.estado.estado === 'hablando' : (audio?.sonando ?? false)}
  velocidad={enVivo ? narrador.estado.velocidad : 1}
  pequeno={escenario.colocacion === 'cuadro'}
/>
