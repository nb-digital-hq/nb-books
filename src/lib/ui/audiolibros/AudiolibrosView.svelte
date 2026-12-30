<!--
  @component
  El destino Audiolibros: lo que se está escuchando, la estantería y, al abrir uno,
  la vista de escucha.

  Contrato: ADR-013 (enmienda del 2026-12-28).
-->
<script lang="ts">
  import { onMount, untrack } from 'svelte';

  import { onDomainEvent, urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import type { AudiobookEntry, BrowseItem, Locator } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_AUDIOLIBROS } from '$lib/i18n/locales/audiolibros';
  import { reloj, tituloDeCapitulo } from '$lib/voz/audiolibro';
  import { audiolibro as a } from '$lib/voz/audiolibro.svelte';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import Cover from '../vistas/Cover.svelte';
  import EmptyState from '../vistas/EmptyState.svelte';
  import EscuchaView from './EscuchaView.svelte';

  interface Props {
    /** Si se ve lo que suena o la estantería. */
    escuchando?: boolean;
    alPreparar: () => void;
    alLeer: (fileId: string, locator: Locator) => void;
    /** El narrador en pantalla, tal como se guarda. */
    escenario?: string;
    alCambiarEscenario?: (nuevo: string) => void;
  }

  let {
    escuchando = $bindable(false),
    alPreparar,
    alLeer,
    escenario = '',
    alCambiarEscenario = () => {}
  }: Props = $props();

  const POR_PAGINA = 60;

  const t = $derived(TEXTOS_DE_AUDIOLIBROS[idioma()]);

  let entradas = $state.raw<AudiobookEntry[]>([]);
  let fichas = $state.raw<Record<string, BrowseItem>>({});
  let hayMas = $state(false);
  let estado = $state<'cargando' | 'listo' | 'fallo'>('cargando');

  async function leer(desdeCero = true) {
    try {
      const cuantas = desdeCero ? Math.max(POR_PAGINA, entradas.length) : POR_PAGINA;
      const { audiobooks } = await import('$core/ipc/voz');
      const pagina = await audiobooks(cuantas, desdeCero ? 0 : entradas.length);
      entradas = desdeCero ? pagina.entries : [...entradas, ...pagina.entries];
      const nuevas = Object.fromEntries(pagina.books.map((b) => [b.editionId, b]));
      fichas = desdeCero ? nuevas : { ...fichas, ...nuevas };
      hayMas = pagina.entries.length === cuantas;
      estado = 'listo';
    } catch {
      if (entradas.length === 0) estado = 'fallo';
    }
  }

  // Cerrado desde la barra ya no hay nada que ver: se vuelve a la estantería.
  $effect(() => {
    if (escuchando && !a.libro && !a.cargando && !a.fallo) escuchando = false;
  });

  // Al volver de escuchar se lee otra vez: el orden y lo que queda han cambiado.
  $effect(() => {
    if (!escuchando) untrack(() => void leer());
  });

  onMount(() => {
    const sub = onDomainEvent('AudioJobFinished', () => void leer());
    return () => void sub.then((soltar) => soltar());
  });

  const primera = $derived(
    entradas.find((e) => e.listenedAt !== null && !e.finished && (e.positionMs ?? 0) > 0) ?? null
  );

  /** Con el que suena, lo que dice el reproductor: el apunte va unos segundos detrás. */
  const lleva = (e: AudiobookEntry) =>
    a.libro?.sectionId === e.sectionId ? a.ms : (e.positionMs ?? 0);

  function resumen(e: AudiobookEntry): string {
    if (e.finished) return t.terminado;
    const ms = lleva(e);
    return ms > 0
      ? t.quedan.replace('{t}', reloj(e.durationMs - ms))
      : t.dura.replace('{t}', reloj(e.durationMs));
  }

  const portada = (e: AudiobookEntry, tamano: number) =>
    fichas[e.editionId]?.coverPath
      ? urlPortada('libro', e.editionId, tamano, versionDePortada(e.editionId))
      : null;
  const tituloDe = (e: AudiobookEntry) => fichas[e.editionId]?.title ?? e.title;

  function escuchar(e: AudiobookEntry) {
    void a.abrir(e.sectionId, fichas[e.editionId] ?? null);
    escuchando = true;
  }
</script>

{#if escuchando && (a.libro || a.fallo)}
  <EscuchaView
    alVolver={() => (escuchando = false)}
    {alPreparar}
    {alLeer}
    {escenario}
    {alCambiarEscenario}
  />
{:else if escuchando && a.cargando}
  <p class="nb-abriendo" role="status">{t.abriendo}</p>
{:else}
  <section class="nb-audiolibros" aria-label={t.titulo}>
    <header class="nb-audiolibros-cabecera">
      <div>
        <h1>{t.titulo}</h1>
        <p>{t.subtitulo}</p>
      </div>
      {#if entradas.length > 0}
        <Button variante="primario" onclick={alPreparar}>
          <Icon nombre="mas" tamano={18} />
          {t.preparar}
        </Button>
      {/if}
    </header>

    {#if estado === 'fallo'}
      <EmptyState icono="advertencia" mensaje={t.noCarga}>
        {#snippet accion()}
          <Button onclick={() => void leer()}>{t.reintentar}</Button>
        {/snippet}
      </EmptyState>
    {:else if estado === 'listo' && entradas.length === 0}
      <EmptyState icono="auriculares" mensaje={t.vacio}>
        {#snippet accion()}
          <Button variante="primario" onclick={alPreparar}>{t.preparar}</Button>
        {/snippet}
      </EmptyState>
    {:else if entradas.length > 0}
      {#if primera}
        {@const e = primera}
        <article class="nb-seguir">
          <div class="nb-seguir-portada">
            <Cover titulo={tituloDe(e)} imagen={portada(e, 400)} fluida />
          </div>
          <div class="nb-seguir-datos">
            <p class="nb-rotulo">{t.seguirEscuchando}</p>
            <h2>{tituloDe(e)}</h2>
            <p class="nb-detalle">
              {e.whole ? (fichas[e.editionId]?.authors ?? '') : tituloDeCapitulo(e.title)}
            </p>
            <div class="nb-avance">
              <span class="nb-carril"
                ><span style:width="{(lleva(e) / Math.max(1, e.durationMs)) * 100}%"></span></span
              >
              <span class="nb-detalle">{resumen(e)}</span>
            </div>
            <div>
              <Button variante="primario" onclick={() => escuchar(e)}>
                <Icon nombre="reproducir" tamano={18} />
                {t.seguirEscuchando}
              </Button>
            </div>
          </div>
        </article>
      {/if}

      <h2 class="nb-todos">{t.todos}</h2>
      <ul class="nb-rejilla">
        {#each entradas as e (e.sectionId)}
          <li>
            <button
              type="button"
              class="nb-audiolibro"
              aria-label="{t.escuchar}: {tituloDe(e)}{e.whole ? '' : `, ${e.title}`}"
              onclick={() => escuchar(e)}
            >
              <span class="nb-caratula">
                <Cover
                  titulo={tituloDe(e)}
                  autor={fichas[e.editionId]?.authors}
                  imagen={portada(e, 400)}
                  fluida
                  progreso={lleva(e) > 0 && !e.finished
                    ? lleva(e) / Math.max(1, e.durationMs)
                    : null}
                />
                <span class="nb-sonar"><Icon nombre="reproducir" tamano={20} /></span>
              </span>
              <span class="nb-titulo">{tituloDe(e)}</span>
              {#if !e.whole}<span class="nb-detalle">{tituloDeCapitulo(e.title)}</span>{/if}
              <span class="nb-detalle"
                >{resumen(e)}{e.status === 'partial' ? ` · ${t.aMedias}` : ''}</span
              >
            </button>
          </li>
        {/each}
      </ul>
      {#if hayMas}
        <div class="nb-mas"><Button onclick={() => void leer(false)}>{t.verMas}</Button></div>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .nb-audiolibros {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-5);
    min-height: 100%;
    box-sizing: border-box;
    padding: var(--nb-space-5) var(--nb-space-6) var(--nb-space-6);
  }

  .nb-audiolibros-cabecera {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-3);
  }

  h1,
  h2,
  p {
    margin: 0;
  }

  h1 {
    font-size: var(--nb-text-2xl);
  }

  .nb-audiolibros-cabecera p,
  .nb-detalle {
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-seguir {
    display: grid;
    grid-template-columns: 9rem minmax(0, 1fr);
    align-items: center;
    gap: var(--nb-space-6);
    padding: var(--nb-space-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-hero);
    background: linear-gradient(110deg, var(--nb-velo), var(--m3c-surface-container) 75%);
    box-shadow: var(--nb-sombra-tarjeta);
  }

  .nb-seguir-portada {
    min-width: 0;
  }

  .nb-seguir-datos {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    min-width: 0;
  }

  .nb-seguir h2 {
    font-family: var(--nb-font-display);
    font-size: var(--nb-text-xl);
    overflow-wrap: anywhere;
  }

  .nb-rotulo {
    font-size: var(--nb-text-sm);
    font-weight: 600;
    color: var(--m3c-on-surface-variant);
  }

  .nb-avance {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    max-width: 32rem;
    margin: var(--nb-space-2) 0;
    font-variant-numeric: tabular-nums;
  }

  .nb-carril {
    flex: 1;
    height: 6px;
    overflow: hidden;
    border-radius: var(--nb-radius-full);
    background: color-mix(in srgb, var(--m3c-on-surface) 12%, transparent);
  }

  .nb-carril > span {
    display: block;
    height: 100%;
    background: var(--m3c-primary);
  }

  .nb-todos {
    font-size: var(--nb-text-lg);
  }

  .nb-rejilla {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
    gap: var(--nb-space-5) var(--nb-space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-audiolibro {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    width: 100%;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .nb-caratula {
    position: relative;
    display: block;
    margin-bottom: var(--nb-space-2);
  }

  .nb-sonar {
    position: absolute;
    right: var(--nb-space-2);
    bottom: var(--nb-space-3);
    display: grid;
    place-items: center;
    width: 2.75rem;
    height: 2.75rem;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    box-shadow: var(--m3-elevation-2);
    opacity: 0;
    transition: opacity var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-audiolibro:hover .nb-sonar,
  .nb-audiolibro:focus-visible .nb-sonar {
    opacity: 1;
  }

  .nb-titulo {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    font-size: var(--nb-text-sm);
    font-weight: 600;
  }

  .nb-mas {
    display: flex;
    justify-content: center;
  }

  .nb-abriendo {
    display: grid;
    place-items: center;
    height: 100%;
    color: var(--m3c-on-surface-variant);
  }
</style>
