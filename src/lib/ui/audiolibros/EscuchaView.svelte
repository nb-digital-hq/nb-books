<!--
  @component
  Lo que suena, a pantalla completa de la vista: la portada, el texto que se ilumina
  frase a frase y los capítulos. Los mandos están abajo, en `BarraAudiolibro`.

  Contrato: `docs/architecture/voice-services.md`, sección 5.3.
-->
<script lang="ts">
  import { tick, untrack } from 'svelte';

  import { urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import type { AudiobookLine, Locator } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_AUDIOLIBROS } from '$lib/i18n/locales/audiolibros';
  import { reloj, tituloDeCapitulo } from '$lib/voz/audiolibro';
  import { audiolibro as a } from '$lib/voz/audiolibro.svelte';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import { tintasDePortada } from '../librero/color';
  import { leerEscenario } from '../narrador/aspecto';
  import Cover from '../vistas/Cover.svelte';

  interface Props {
    alVolver: () => void;
    alPreparar: () => void;
    alLeer: (fileId: string, locator: Locator) => void;
    /** El narrador en pantalla, tal como se guarda. */
    escenario: string;
    alCambiarEscenario: (nuevo: string) => void;
  }

  let { alVolver, alPreparar, alLeer, escenario, alCambiarEscenario }: Props = $props();

  const t = $derived(TEXTOS_DE_AUDIOLIBROS[idioma()]);
  const titulo = $derived(a.ficha?.title ?? a.libro?.title ?? '');
  const capitulos = $derived(a.libro?.chapters ?? []);
  const fileId = $derived(a.ficha?.fileId ?? null);

  /** Las frases, agrupadas en los párrafos del libro. */
  const parrafos = $derived.by(() => {
    const grupos: AudiobookLine[][] = [];
    for (const linea of a.lineas) {
      const ultimo = grupos[grupos.length - 1];
      if (linea.paragraph || !ultimo) grupos.push([linea]);
      else ultimo.push(linea);
    }
    return grupos;
  });

  /** Lo que se abre a la derecha del texto. */
  let alLado = $state<'capitulos' | 'narrador' | null>(null);
  const verCapitulos = $derived(alLado === 'capitulos');
  const elNarrador = $derived(leerEscenario(escenario));

  function abrirNarrador() {
    if (alLado === 'narrador') {
      alLado = null;
      return;
    }
    // Quien lo pide lo quiere ver: se enciende solo, y dentro están sus opciones.
    if (!elNarrador.visible) alCambiarEscenario(JSON.stringify({ ...elNarrador, visible: true }));
    alLado = 'narrador';
  }

  const portada = $derived(
    a.libro && a.ficha?.coverPath
      ? urlPortada('libro', a.libro.editionId, 800, versionDePortada(a.libro.editionId))
      : null
  );
  let colores = $state<[string, string] | undefined>();
  $effect(() => {
    if (!elNarrador.visible || !portada) return;
    let vigente = true;
    void tintasDePortada(portada).then((tintas) => {
      if (vigente && tintas) colores = [tintas.fondo, tintas.segundo];
    });
    return () => {
      vigente = false;
    };
  });

  let texto = $state<HTMLElement | null>(null);
  let lista = $state<HTMLElement | null>(null);
  /** Quien mueve el texto con la mano está mirando otra cosa: no se le arrastra. */
  let siguiendo = $state(true);

  const actual = $derived(a.linea?.ordinal ?? -1);

  function centrar(caja: HTMLElement | null, elemento: Element | null | undefined, suave: boolean) {
    if (!caja || !elemento) return;
    const c = caja.getBoundingClientRect();
    const e = elemento.getBoundingClientRect();
    const quieto = matchMedia('(prefers-reduced-motion: reduce)').matches;
    caja.scrollTo({
      top: caja.scrollTop + e.top - c.top - (c.height - e.height) * 0.42,
      behavior: suave && !quieto ? 'smooth' : 'auto'
    });
  }

  let anteriores: readonly AudiobookLine[] = [];
  $effect(() => {
    const orden = actual;
    const lineas = a.lineas;
    if (!siguiendo || orden < 0) return;
    // Al llegar otra ventana de frases el texto cambia de sitio: se recoloca sin
    // animar, o se vería pasar entero.
    const mismas = lineas === anteriores;
    anteriores = lineas;
    void tick().then(() => centrar(texto, texto?.querySelector(`[data-orden="${orden}"]`), mismas));
  });

  $effect(() => {
    if (!verCapitulos) return;
    void tick().then(() =>
      untrack(() => centrar(lista, lista?.querySelector('[aria-current="true"]'), false))
    );
  });

  function irA(ms: number) {
    siguiendo = true;
    a.irA(ms);
    if (!a.sonando) a.reproducir();
  }

  function soltar(evento: KeyboardEvent) {
    if (['ArrowUp', 'ArrowDown', 'PageUp', 'PageDown', 'Home', 'End'].includes(evento.key))
      siguiendo = false;
  }
</script>

<section class="nb-escucha" aria-label={titulo}>
  <header class="nb-escucha-cabecera">
    <button type="button" class="nb-pildora" onclick={alVolver}>
      <Icon nombre="atras" tamano={18} />
      {t.volver}
    </button>
    <span class="nb-hueco"></span>
    {#if fileId}
      <button
        type="button"
        class="nb-pildora"
        onclick={() => {
          const donde = a.donde;
          if (donde) {
            a.pausar();
            alLeer(fileId, donde);
          }
        }}
      >
        <Icon nombre="lector" tamano={18} />
        {t.leerAqui}
      </button>
    {/if}
    <button
      type="button"
      class="nb-pildora"
      class:nb-activa={alLado === 'narrador'}
      aria-pressed={alLado === 'narrador'}
      onclick={abrirNarrador}
    >
      <Icon nombre="voz" tamano={18} />
      {t.narrador}
    </button>
    {#if capitulos.length > 1}
      <button
        type="button"
        class="nb-pildora"
        class:nb-activa={verCapitulos}
        aria-pressed={verCapitulos}
        onclick={() => (alLado = verCapitulos ? null : 'capitulos')}
      >
        <Icon nombre="indice" tamano={18} />
        {t.capitulos}
      </button>
    {/if}
  </header>

  <div
    class="nb-escucha-cuerpo"
    class:nb-con-lateral={alLado !== null}
    data-lateral={alLado}
    data-narrador={elNarrador.visible || undefined}
  >
    {#if elNarrador.visible}
      <div class="nb-escucha-narrador">
        {#await import('../narrador/suelto') then { Narrador }}
          <Narrador
            escenario={elNarrador}
            frase={a.linea?.text ?? ''}
            avance={a.linea
              ? (a.ms - a.linea.startMs) / Math.max(1, a.linea.endMs - a.linea.startMs)
              : null}
            sonando={a.sonando}
            velocidad={a.velocidad}
            libro={colores}
          />
        {/await}
      </div>
    {:else}
      <div class="nb-escucha-obra">
        <div class="nb-escucha-portada">
          <Cover {titulo} autor={a.ficha?.authors} imagen={portada} fluida />
        </div>
        <h1>{titulo}</h1>
        {#if a.ficha?.authors}<p class="nb-escucha-autor">{a.ficha.authors}</p>{/if}
        {#if a.capitulo}
          <p class="nb-escucha-capitulo">{tituloDeCapitulo(a.capitulo.title)}</p>
        {/if}
      </div>
    {/if}

    <div class="nb-escucha-lado">
      {#if a.fallo}
        <div class="nb-aviso" role="alert">
          <Icon nombre="advertencia" tamano={28} />
          <p>{t.noSuena}</p>
          <Button onclick={alPreparar}>{t.volverAPreparar}</Button>
        </div>
      {:else if a.libro && a.libro.lines === 0}
        <div class="nb-aviso">
          <Icon nombre="voz" tamano={28} />
          <p>{t.sinFrases}</p>
          <Button onclick={alPreparar}>{t.volverAPreparar}</Button>
        </div>
      {:else}
        <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
        <div
          class="nb-texto"
          bind:this={texto}
          role="region"
          aria-label={t.texto}
          onwheel={() => (siguiendo = false)}
          ontouchmove={() => (siguiendo = false)}
          onkeydown={soltar}
        >
          {#each parrafos as frases (frases[0]?.ordinal)}
            <p>
              {#each frases as linea (linea.ordinal)}
                <button
                  type="button"
                  class="nb-frase"
                  class:nb-dicha={linea.ordinal < actual}
                  class:nb-suena={linea.ordinal === actual}
                  data-orden={linea.ordinal}
                  aria-current={linea.ordinal === actual ? 'true' : undefined}
                  title={t.irA.replace('{t}', reloj(linea.startMs))}
                  onclick={() => irA(linea.startMs)}>{linea.text}</button
                >{' '}
              {/each}
            </p>
          {/each}
        </div>
        {#if !siguiendo}
          <button
            type="button"
            class="nb-pildora nb-activa nb-volver-a-lo-que-suena"
            onclick={() => (siguiendo = true)}
          >
            <Icon nombre="auriculares" tamano={18} />
            {t.volverALoQueSuena}
          </button>
        {/if}
      {/if}
    </div>

    {#if verCapitulos}
      <nav class="nb-capitulos" aria-label={t.capitulos} bind:this={lista}>
        <ol>
          {#each capitulos as capitulo, i (i)}
            <li>
              <button
                type="button"
                class="nb-capitulo"
                aria-current={i === a.indiceDeCapitulo ? 'true' : undefined}
                onclick={() => irA(capitulo.startMs)}
              >
                <span class="nb-capitulo-titulo">{tituloDeCapitulo(capitulo.title)}</span>
                <span class="nb-capitulo-dura">{reloj(capitulo.endMs - capitulo.startMs)}</span>
              </button>
            </li>
          {/each}
        </ol>
      </nav>
    {:else if alLado === 'narrador'}
      <div class="nb-capitulos nb-opciones">
        {#await import('../narrador/AjustesDelNarrador.svelte') then { default: Ajustes }}
          <Ajustes guardado={escenario} sinSitio alCambiar={alCambiarEscenario} />
        {/await}
      </div>
    {/if}
  </div>
</section>

<style>
  .nb-escucha {
    container-type: inline-size;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: var(--nb-space-4);
    height: 100%;
    box-sizing: border-box;
    padding: var(--nb-space-4) var(--nb-space-6) 0;
    overflow: hidden;
    background: radial-gradient(
      circle at 22% 40%,
      color-mix(in srgb, var(--m3c-primary) 16%, transparent),
      transparent 60%
    );
  }

  .nb-escucha-cabecera {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
  }

  .nb-hueco {
    flex: 1;
  }

  .nb-pildora {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-2);
    min-height: 2.375rem;
    padding: 0 var(--nb-space-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-pildora:hover {
    background: var(--m3c-surface-container-high);
  }

  .nb-activa {
    border-color: transparent;
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .nb-escucha-cuerpo {
    display: grid;
    grid-template-columns: minmax(13rem, 24rem) minmax(0, 1fr);
    gap: var(--nb-space-7);
    min-height: 0;
  }

  .nb-con-lateral {
    grid-template-columns: minmax(13rem, 20rem) minmax(0, 1fr) minmax(14rem, 19rem);
    gap: var(--nb-space-5);
  }

  .nb-escucha-narrador {
    min-height: 0;
    margin-bottom: var(--nb-space-4);
    overflow: hidden;
    border-radius: var(--nb-radio-tarjeta);
  }

  .nb-escucha-obra {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--nb-space-2);
    min-height: 0;
    padding-bottom: var(--nb-space-5);
    text-align: center;
    container-type: size;
  }

  .nb-escucha-obra > :global(*) {
    flex: 0 0 auto;
    max-width: 100%;
  }

  /* La altura manda: una portada de libro es alta, y con la ventana baja dejaba
     fuera el título. */
  .nb-escucha-portada {
    width: min(100%, 42cqh);
    margin-bottom: var(--nb-space-3);
  }

  .nb-escucha-portada :global(.nb-portada) {
    box-shadow: var(--m3-elevation-3);
  }

  h1 {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    margin: 0;
    overflow: hidden;
    font-family: var(--nb-font-display);
    font-size: var(--nb-text-xl);
    line-height: 1.2;
    overflow-wrap: anywhere;
  }

  .nb-escucha-autor,
  .nb-escucha-capitulo {
    margin: 0;
    font-size: var(--nb-text-md);
    color: var(--m3c-on-surface-variant);
  }

  .nb-escucha-capitulo {
    font-size: var(--nb-text-sm);
    font-weight: 600;
    color: var(--m3c-on-surface-variant);
  }

  .nb-escucha-lado {
    position: relative;
    min-width: 0;
    min-height: 0;
  }

  .nb-texto {
    height: 100%;
    box-sizing: border-box;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: 30vh var(--nb-space-3);
    font-family: var(--nb-font-lectura);
    font-size: var(--nb-text-xl);
    line-height: 1.65;
    scrollbar-width: none;
  }

  .nb-texto::-webkit-scrollbar {
    display: none;
  }

  .nb-texto p {
    max-width: 42rem;
    margin: 0 auto var(--nb-space-5);
  }

  /* Cada frase es un botón que fluye como texto: así el teclado también llega. */
  .nb-frase {
    display: inline;
    padding: 0;
    border: none;
    border-radius: var(--nb-radius-xs);
    background: none;
    color: color-mix(in srgb, var(--m3c-on-surface) 64%, var(--m3c-surface));
    font: inherit;
    text-align: left;
    cursor: pointer;
    user-select: text;
    transition: color var(--nb-motion-base) var(--nb-easing);
  }

  .nb-frase:hover {
    color: var(--m3c-on-surface);
  }

  .nb-dicha {
    color: color-mix(in srgb, var(--m3c-on-surface) 82%, var(--m3c-surface));
  }

  .nb-suena,
  .nb-suena:hover {
    /* Color y fondo: con un acento casi negro, como el del papel sepia, el color solo no se nota. */
    background: color-mix(in srgb, var(--m3c-primary) 16%, transparent);
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;
    color: var(--m3c-primary);
  }

  .nb-volver-a-lo-que-suena {
    position: absolute;
    bottom: var(--nb-space-5);
    left: 50%;
    transform: translateX(-50%);
    box-shadow: var(--m3-elevation-2);
  }

  .nb-aviso {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--nb-space-3);
    height: 100%;
    max-width: 26rem;
    margin: 0 auto;
    text-align: center;
    color: var(--m3c-on-surface-variant);
  }

  .nb-capitulos {
    min-height: 0;
    overflow-y: auto;
    margin-bottom: var(--nb-space-4);
    padding: var(--nb-space-2);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
  }

  .nb-opciones {
    padding: 0 var(--nb-space-4) var(--nb-space-4);
  }

  .nb-capitulos ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-capitulo {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--nb-space-3);
    width: 100%;
    padding: var(--nb-space-2) var(--nb-space-3);
    border: none;
    border-radius: var(--nb-radius-md);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    text-align: left;
    cursor: pointer;
  }

  .nb-capitulo:hover {
    background: var(--m3c-surface-container-high);
  }

  .nb-capitulo[aria-current='true'] {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }

  .nb-capitulo-titulo {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .nb-capitulo-dura {
    flex: 0 0 auto;
    font-size: var(--nb-text-xs);
    font-variant-numeric: tabular-nums;
    opacity: 0.8;
  }

  /* Sin ancho para tres columnas cede la portada: sigue en la barra de abajo. */
  @container (max-width: 62rem) {
    .nb-con-lateral {
      grid-template-columns: minmax(0, 1fr) minmax(14rem, 18rem);
    }

    .nb-con-lateral .nb-escucha-obra,
    .nb-con-lateral[data-lateral='capitulos'] .nb-escucha-narrador,
    /* Eligiendo al narrador, lo que hay que ver es al narrador. */
    .nb-con-lateral[data-lateral='narrador'][data-narrador] .nb-escucha-lado {
      display: none;
    }
  }

  @container (max-width: 44rem) {
    .nb-escucha-cuerpo:not(.nb-con-lateral) {
      grid-template-columns: minmax(0, 1fr);
    }

    .nb-escucha-cuerpo[data-narrador]:not(.nb-con-lateral) {
      grid-template-rows: minmax(0, 2fr) minmax(0, 3fr);
      gap: 0;
    }

    .nb-escucha-obra {
      display: none;
    }
  }
</style>
