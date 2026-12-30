<!--
  @component
  La página de la biblioteca como un librero: baldas de madera con los lomos de sus
  libros, más gruesos cuanto más largos, y algún adorno.

  Los lomos son botones con el mismo comportamiento que las tarjetas. Todo está
  quieto: solo se mueve el libro que se elige, que sale un poco de la balda.

  Contrato: docs/design/ui-conventions.md.
-->
<script lang="ts">
  import { urlPortada, libraryLengths } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import { porcentajeLeido } from '$core/progreso';
  import type { BrowseItem } from '$lib/bindings';
  import { ADORNOS, imagenDeAdorno } from './adornos';
  import { type Tintas, tintasDePortada, tintasDeTela, tintasSabidas } from './color';
  import type { AspectoDelLibrero } from './aspecto';
  import { cabeElAutor, DOS_RENGLONES, HUECO, LETRA_MAYOR, lomoDe, repartir } from './librero';
  import { tablonesDe } from './madera';
  import { recortarTitulos } from './recortar';

  interface Props {
    items: readonly BrowseItem[];
    aspecto: AspectoDelLibrero;
    /** Lo que mide de alto el sitio que tiene. */
    alto: number;
    ocupado?: boolean;
    esElegido: (item: BrowseItem) => boolean;
    esMarcado: (item: BrowseItem) => boolean;
    autores: (item: BrowseItem) => string;
    textoLeido: string;
    textoNoDisponible: string;
    alEnfocar: (item: BrowseItem) => void;
    alPulsar: (item: BrowseItem) => void;
    alAbrir: (item: BrowseItem) => void;
    alPedirMenu: (evento: MouseEvent, item: BrowseItem) => void;
    alTeclear: (evento: KeyboardEvent, item: BrowseItem) => void;
    /** Por si el largo no se puede pedir, como en las pruebas de la vista. */
    pedirLargos?: typeof libraryLengths;
  }

  let {
    items,
    aspecto,
    alto,
    ocupado = false,
    esElegido,
    esMarcado,
    autores,
    textoLeido,
    textoNoDisponible,
    alEnfocar,
    alPulsar,
    alAbrir,
    alPedirMenu,
    alTeclear,
    pedirLargos = libraryLengths
  }: Props = $props();

  /** El marco del mueble y su zócalo. */
  const MARCO = 18;
  const CANTO = 20;

  let ancho = $state(0);
  let largos = $state.raw<ReadonlyMap<string, number>>(new Map());
  let tintas = $state.raw<ReadonlyMap<string, Tintas>>(new Map());

  $effect(() => {
    const ids = items.map((i) => i.editionId);
    let vigente = true;
    void pedirLargos(ids)
      .then((lista) => {
        if (vigente) largos = new Map(lista.map((l) => [l.editionId, l.fragments]));
      })
      // Sin saberlo, todos salen de grosor medio: se pueden elegir igual.
      .catch(() => undefined);
    return () => {
      vigente = false;
    };
  });

  const portadaDe = (item: BrowseItem) =>
    item.coverPath
      ? urlPortada('libro', item.editionId, 96, versionDePortada(item.editionId))
      : null;

  $effect(() => {
    const pendientes = items.flatMap((i) => {
      const url = portadaDe(i);
      return url ? [[i.editionId, url] as const] : [];
    });
    let vigente = true;
    void Promise.all(
      pendientes.map(async ([id, url]) => [id, await tintasDePortada(url)] as const)
    ).then((lista) => {
      // Juntas: una a una, el librero entero se repintaría por cada portada.
      if (vigente) tintas = new Map(lista.flatMap(([id, t]) => (t ? [[id, t] as const] : [])));
    });
    return () => {
      vigente = false;
    };
  });

  function tintasDe(item: BrowseItem): Tintas {
    const url = portadaDe(item);
    return (
      tintas.get(item.editionId) ??
      (url ? tintasSabidas(url) : undefined) ??
      tintasDeTela(item.title)
    );
  }

  const lomos = $derived(items.map((i) => lomoDe(i, largos.get(i.editionId))));
  const baldas = $derived(
    ancho > 0
      ? repartir(lomos, ancho, aspecto.decoracion, Math.floor((alto - MARCO * 3) / (HUECO + CANTO)))
      : []
  );
  const tablones = $derived(tablonesDe(aspecto.madera));

  let mueble = $state<HTMLElement>();
  $effect(() => {
    // Los lomos deciden cuánto cabe: al cambiar ellos o la letra, se vuelve a mirar.
    void lomos;
    void baldas;
    const raiz = mueble;
    if (!raiz) return;
    let vigente = true;
    recortarTitulos(raiz);
    if (document.fonts?.status === 'loading')
      void document.fonts.ready.then(() => {
        if (vigente) recortarTitulos(raiz);
      });
    return () => {
      vigente = false;
    };
  });

  /** Lo que dice el lector de pantalla y el rótulo al pasar por encima. */
  function rotulo(item: BrowseItem): string {
    const partes = [item.title, autores(item)];
    const leido = porcentajeLeido(item.progression) ?? 0;
    if (leido > 0) partes.push(`${leido} % ${textoLeido}`);
    if (item.availability !== 'available') partes.push(textoNoDisponible);
    return partes.filter(Boolean).join(' · ');
  }
</script>

<div class="nb-librero-ventana">
  <div
    class="nb-librero"
    bind:this={mueble}
    aria-busy={ocupado || undefined}
    data-madera={aspecto.madera}
    style:--canto-img={tablones.canto}
    style:--fondo-img={tablones.fondo}
    style:--hueco="{HUECO}px"
    style:--canto="{CANTO}px"
    style:--marco="{MARCO}px"
  >
    <div class="nb-librero-medida" bind:clientWidth={ancho}></div>
    {#each baldas as balda, n (n)}
      <div class="nb-balda" style:--corre="{(n * 211) % 768}px">
        <ul class="nb-balda-fila">
          {#each balda.piezas as pieza, k (pieza.tipo === 'libro' ? items[pieza.indice]?.editionId : `adorno-${k}`)}
            {#if pieza.tipo === 'adorno'}
              {@const a = ADORNOS[pieza.nombre]}
              <li class="nb-balda-adorno" aria-hidden="true" style:width="{a.ancho}px">
                <img
                  src={imagenDeAdorno(pieza.nombre)}
                  alt=""
                  width={a.ancho}
                  height={a.alto}
                  draggable="false"
                />
              </li>
            {:else}
              {@const item = items[pieza.indice]}
              {@const lomo = lomos[pieza.indice]}
              {#if item && lomo}
                {@const t = tintasDe(item)}
                {@const leido = porcentajeLeido(item.progression) ?? 0}
                <li class="nb-balda-libro" data-recostado={pieza.recostado || undefined}>
                  <button
                    type="button"
                    class="nb-tomo"
                    data-forma={lomo.encuadernacion}
                    data-ausente={item.availability !== 'available' || undefined}
                    data-marcado={esMarcado(item) || undefined}
                    aria-current={esElegido(item) ? 'true' : undefined}
                    aria-label={rotulo(item)}
                    title={rotulo(item)}
                    style:width="{lomo.ancho}px"
                    style:height="{lomo.alto}px"
                    style:--tela={t.fondo}
                    style:--segundo={t.segundo}
                    style:--letra={t.titulo}
                    style:--letra-segundo={t.enSegundo}
                    onfocus={() => alEnfocar(item)}
                    onclick={() => alPulsar(item)}
                    ondblclick={() => alAbrir(item)}
                    oncontextmenu={(e) => alPedirMenu(e, item)}
                    onkeydown={(e) => alTeclear(e, item)}
                  >
                    {#if leido > 0 && leido < 100}
                      <span class="nb-tomo-cinta"></span>
                    {/if}
                    <span
                      class="nb-tomo-titulo"
                      data-dos={lomo.ancho >= DOS_RENGLONES || undefined}
                      data-ancho={lomo.ancho >= LETRA_MAYOR || undefined}
                      ><span data-titulo={item.title}>{item.title}</span></span
                    >
                    {#if cabeElAutor(item.title, lomo) && item.authors}
                      <span class="nb-tomo-autor"><span>{autores(item)}</span></span>
                    {/if}
                  </button>
                </li>
              {/if}
            {/if}
          {/each}
        </ul>
      </div>
    {/each}
  </div>
</div>

<style>
  .nb-librero-ventana {
    padding: var(--nb-space-3) var(--nb-space-4) var(--nb-space-5);
  }

  .nb-librero {
    position: relative;
    padding: var(--marco) var(--marco) 0;
    border-radius: var(--nb-radius-sm);
    background: var(--canto-img);
    box-shadow:
      inset 0 1px 0 color-mix(in srgb, var(--nb-librero-luz) 35%, transparent),
      0 14px 34px color-mix(in srgb, var(--nb-librero-sombra) 38%, transparent);
  }

  .nb-librero-medida {
    height: 0;
  }

  /* La trasera, en penumbra hacia arriba y a los lados, donde el mueble la tapa. */
  .nb-balda {
    position: relative;
    height: calc(var(--hueco) + var(--canto));
    background:
      linear-gradient(
        to bottom,
        color-mix(in srgb, var(--nb-librero-sombra) 62%, transparent),
        transparent 34%
      ),
      linear-gradient(
        to right,
        color-mix(in srgb, var(--nb-librero-sombra) 46%, transparent),
        transparent 5%,
        transparent 95%,
        color-mix(in srgb, var(--nb-librero-sombra) 46%, transparent)
      ),
      var(--fondo-img) var(--corre) 0;
  }

  /* El tablón: su canto con luz arriba, y la sombra que deja debajo. */
  .nb-balda::after {
    content: '';
    position: absolute;
    inset: auto 0 0;
    height: var(--canto);
    background:
      linear-gradient(
        to bottom,
        color-mix(in srgb, var(--nb-librero-luz) 42%, transparent),
        transparent 14%,
        transparent 62%,
        color-mix(in srgb, var(--nb-librero-sombra) 52%, transparent)
      ),
      var(--canto-img) var(--corre) 0;
  }

  .nb-balda-fila {
    display: flex;
    align-items: flex-end;
    height: var(--hueco);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-balda-adorno {
    flex: none;
    margin-inline: auto;
  }

  .nb-balda-adorno img {
    display: block;
    filter: drop-shadow(5px 3px 4px color-mix(in srgb, var(--nb-librero-sombra) 48%, transparent));
  }

  .nb-balda-libro {
    flex: none;
  }

  .nb-balda-libro[data-recostado] {
    margin-left: var(--nb-space-6);
    transform: rotate(-7deg);
    transform-origin: 0 100%;
  }

  .nb-tomo {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    box-sizing: border-box;
    padding: var(--nb-space-3) 0;
    border: none;
    border-radius: var(--nb-radius-xs) var(--nb-radius-xs) 0 0;
    color: var(--letra);
    /* El lomo es curvo: luz a un tercio y sombra en los bordes. */
    background:
      linear-gradient(
        to right,
        color-mix(in srgb, var(--nb-librero-sombra) 46%, transparent),
        transparent 16%,
        color-mix(in srgb, var(--nb-librero-luz) 17%, transparent) 32%,
        transparent 56%,
        color-mix(in srgb, var(--nb-librero-sombra) 42%, transparent)
      ),
      var(--tela);
    box-shadow:
      inset 0 1px 0 color-mix(in srgb, var(--nb-librero-luz) 34%, transparent),
      3px 0 5px color-mix(in srgb, var(--nb-librero-sombra) 34%, transparent);
    cursor: pointer;
    transition: transform var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-tomo:hover {
    filter: brightness(1.12);
  }

  .nb-tomo[aria-current='true'],
  .nb-tomo[data-marcado] {
    z-index: 2;
    transform: translateY(-10px);
    box-shadow:
      0 0 0 2px var(--m3c-primary),
      0 10px 12px color-mix(in srgb, var(--nb-librero-sombra) 55%, transparent);
  }

  .nb-tomo[data-ausente] {
    filter: saturate(0.25) opacity(0.62);
  }

  .nb-tomo-titulo,
  .nb-tomo-autor {
    display: flex;
    align-items: center;
    writing-mode: vertical-rl;
    overflow: hidden;
    text-align: start;
  }

  .nb-tomo-titulo {
    flex: 0 1 auto;
    min-height: 0;
    max-height: 100%;
    font-family: var(--nb-font-lectura);
    font-size: var(--nb-text-sm);
    font-weight: 600;
    line-height: 1.15;
  }

  .nb-tomo-titulo > span,
  .nb-tomo-autor > span {
    max-height: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nb-tomo-titulo[data-ancho] {
    font-size: var(--nb-text-md);
  }

  /*
   * Dos renglones, cortando lo que pase de ahí. Con `line-clamp` WebKitGTK ignora la
   * escritura vertical: el título salía tumbado y por encima de los lomos de al lado.
   */
  .nb-tomo-titulo[data-dos] > span {
    max-width: 2.3em;
    white-space: normal;
  }

  .nb-tomo-autor {
    flex: 1 1 0;
    justify-content: flex-end;
    min-height: 0;
    margin-top: var(--nb-space-2);
    font-size: var(--nb-text-xs);
  }

  /* Los nervios de una encuadernación en piel, dos arriba y dos abajo. */
  .nb-tomo[data-forma='nervios'] {
    padding-block: var(--nb-space-6);
  }

  .nb-tomo[data-forma='nervios']::before {
    --nervio: linear-gradient(
      to bottom,
      color-mix(in srgb, var(--nb-librero-luz) 42%, var(--segundo)),
      var(--segundo) 45%,
      color-mix(in srgb, var(--nb-librero-sombra) 60%, transparent)
    );
    content: '';
    position: absolute;
    inset: 7px 0;
    pointer-events: none;
    background-image: var(--nervio), var(--nervio), var(--nervio), var(--nervio);
    background-position:
      0 0,
      0 10px,
      0 calc(100% - 10px),
      0 100%;
    background-repeat: no-repeat;
    background-size: 100% 5px;
  }

  .nb-tomo[data-forma='etiqueta'] .nb-tomo-titulo {
    align-self: stretch;
    justify-content: center;
    min-height: 58%;
    padding-block: 0;
    padding-inline: var(--nb-space-2);
    color: var(--letra-segundo);
    background:
      linear-gradient(
        to right,
        color-mix(in srgb, var(--nb-librero-sombra) 30%, transparent),
        transparent 20%,
        transparent 70%,
        color-mix(in srgb, var(--nb-librero-sombra) 28%, transparent)
      ),
      var(--segundo);
  }

  .nb-tomo[data-forma='filetes']::before {
    content: '';
    position: absolute;
    inset: 6px 0;
    pointer-events: none;
    border-block: 3px double var(--segundo);
  }

  .nb-tomo[data-forma='bolsillo'] {
    border-top: 12px solid var(--segundo);
    padding-top: var(--nb-space-2);
  }

  /* La cinta de un libro empezado asoma por arriba. */
  .nb-tomo-cinta {
    position: absolute;
    top: -9px;
    left: 58%;
    width: 6px;
    height: 10px;
    border-radius: 1px 1px 0 0;
    background: var(--m3c-primary);
  }

  .nb-tomo[data-forma='bolsillo'] .nb-tomo-cinta {
    top: -21px;
  }

  @media (prefers-reduced-motion: reduce) {
    .nb-tomo {
      transition: none;
    }
  }
</style>
