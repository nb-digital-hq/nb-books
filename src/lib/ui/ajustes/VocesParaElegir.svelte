<!--
  @component
  Las voces de un origen que trae muchas -las del sistema, las de Kokoro-: por idioma, se
  oyen antes de elegir y la elegida suena al elegirla.

  Contrato: docs/architecture/voice-services.md, sección 5.5.
-->
<script lang="ts">
  import { idioma } from '$lib/i18n';
  import { mensajeDeError } from '$lib/i18n/errores';
  import type { VozDisponible } from '$lib/voz/contrato';
  import { idiomaBase } from '$lib/voz/eleccion';
  import type { MuestraDeVoz } from '$lib/voz/muestra.svelte';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import Select from '../Select.svelte';
  import BotonOir from './BotonOir.svelte';

  interface Props {
    voces: readonly VozDisponible[];
    /** La guardada, o vacía: la que corresponda al idioma de cada libro. */
    elegida: string;
    muestra: MuestraDeVoz;
    /** Dice la frase de prueba con esa voz. */
    tocar: (voz: VozDisponible) => Promise<void>;
    texto: (clave: string) => string;
    alElegir: (id: string) => void;
  }

  let { voces, elegida, muestra, tocar, texto, alElegir }: Props = $props();

  let fallo = $state<string | null>(null);
  let abierto = $state<string | null>(null);

  const nombres = $derived(new Intl.DisplayNames([idioma()], { type: 'language' }));
  const nombreDe = (etiqueta: string) => {
    try {
      return nombres.of(etiqueta) ?? etiqueta;
    } catch {
      // Hay catálogos del sistema con etiquetas que no son de ningún estándar.
      return etiqueta;
    }
  };

  const suya = $derived(voces.find((v) => v.id === elegida) ?? null);
  const lenguas = $derived(
    [...new Set(voces.map((v) => idiomaBase(v.idioma)))]
      .map((lengua) => [lengua, nombreDe(lengua)] as const)
      .sort((a, b) => a[1].localeCompare(b[1], idioma()))
  );
  const lengua = $derived.by(() => {
    const quiere = abierto ?? (suya ? idiomaBase(suya.idioma) : idioma());
    return lenguas.some(([l]) => l === quiere) ? quiere : (lenguas[0]?.[0] ?? '');
  });
  const visibles = $derived(voces.filter((v) => idiomaBase(v.idioma) === lengua));
  // Decir «Español» en todas no distingue ninguna; «Español de México», sí.
  const conAcento = $derived(new Set(visibles.map((v) => v.idioma)).size > 1);

  function sonar(voz: VozDisponible) {
    fallo = null;
    tocar(voz).catch((e: unknown) => {
      fallo = e instanceof Error ? texto('vozNoSuena') : mensajeDeError(e);
    });
  }

  function oir(voz: VozDisponible) {
    if (muestra.suena === voz.id) muestra.parar();
    else sonar(voz);
  }

  function elegir(voz: VozDisponible) {
    alElegir(voz.id);
    sonar(voz);
  }
</script>

{#if fallo}<p class="nb-fallo" role="alert">{fallo}</p>{/if}

<div class="nb-cual">
  <p class="nb-ayuda" role="status">
    {#if suya}
      {texto('vozLeeTodo')} <strong>{suya.nombre}</strong>.
    {:else}
      {texto('vozAutomatica')}
    {/if}
  </p>
  {#if suya}
    <Button onclick={() => alElegir('')}>{texto('vozVolverAutomatica')}</Button>
  {/if}
</div>

{#if lenguas.length > 1}
  <div class="nb-cual">
    <span class="nb-ayuda">{texto('vozIdioma')}</span>
    <Select
      etiqueta={texto('vozIdioma')}
      valor={lengua}
      opciones={lenguas}
      alineacion="derecha"
      alCambiar={(valor) => (abierto = valor)}
    />
  </div>
{/if}

<ul class="nb-voces" aria-label={texto('vozVoces')}>
  {#each visibles as voz (voz.id)}
    <li class="nb-voz" data-lee={voz.id === elegida || undefined}>
      <span class="nb-quien">
        <strong>{voz.nombre}</strong>
        {#if conAcento && nombreDe(voz.idioma) !== voz.nombre}
          <span class="nb-ayuda">{nombreDe(voz.idioma)}</span>
        {/if}
      </span>
      <BotonOir id={voz.id} nombre={voz.nombre} {muestra} {texto} onclick={() => oir(voz)} />
      <span class="nb-accion">
        {#if voz.id === elegida}
          <span class="nb-ayuda nb-elegido">
            <Icon nombre="voz" tamano={16} />
            {texto('vozElegida')}
          </span>
        {:else}
          <Button onclick={() => elegir(voz)}>{texto('locutorUsar')}</Button>
        {/if}
      </span>
    </li>
  {/each}
</ul>

<style>
  .nb-cual {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-2) var(--nb-space-4);
  }

  .nb-voces {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-voz {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-2) var(--nb-space-3);
    padding: var(--nb-space-2);
    border-radius: var(--nb-radius-md);
  }

  .nb-voz[data-lee] {
    background: var(--m3c-surface-container-highest);
  }

  .nb-quien strong::first-letter {
    text-transform: uppercase;
  }

  .nb-quien {
    display: flex;
    flex: 1 1 6rem;
    flex-direction: column;
    color: var(--m3c-on-surface);
  }

  .nb-accion {
    display: flex;
    margin-left: auto;
    justify-content: flex-end;
    min-width: 6.5rem;
  }

  .nb-elegido {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-1);
  }
</style>
