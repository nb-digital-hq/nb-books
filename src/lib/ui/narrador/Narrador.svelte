<!--
  @component
  Quien narra, en pantalla: un personaje que lee en su sala lo que está sonando, con
  un globo donde se va escribiendo.

  Es un adorno de la voz y no un control: no se puede enfocar y el lector de pantalla
  no lo ve, porque lo que dice el globo ya está en el libro.

  No se mueve nada si no suena nada: callado un rato se duerme y deja de dibujarse.
  Con movimiento reducido se queda quieto y solo cambia el texto.

  Contrato: docs/architecture/voice-services.md.
-->
<script lang="ts">
  import { untrack } from 'svelte';

  import { type Escenario, lookDe } from './aspecto';
  import { encuadrar, Escena, sobreLaCabeza } from './escena';
  import { enElGlobo } from './globo';
  import { duracionDe, gestoDe, QUIETO_A } from './vida';

  interface Props {
    escenario: Escenario;
    /** Lo que se está diciendo, o vacío si no se sabe. */
    frase?: string;
    sonando: boolean;
    velocidad?: number;
    /** Por dónde va la frase, de 0 a 1, si la voz lo sabe. Si no, se calcula. */
    avance?: number | null;
    /** Los dos colores del libro. */
    libro?: readonly [string, string];
    /** En pequeño: el globo va debajo y no encima. */
    pequeno?: boolean;
  }

  let {
    escenario,
    frase = '',
    sonando,
    velocidad = 1,
    avance = null,
    libro = ['#8c3038', '#e0bd72'],
    pequeno = false
  }: Props = $props();

  /** Como el píxel de siempre: más fotogramas no lo harían más suave. */
  const POR_SEGUNDO = 12;

  let lienzo = $state<HTMLCanvasElement | null>(null);
  let [ancho, alto] = $state([0, 0]);
  /** Píxeles de pantalla por cada uno de CSS. */
  let densidad = $state(1);
  let quieto = $state(false);
  /** Por dónde va lo que se enseña en el globo. */
  let dicho = $state(0);

  $effect(() => {
    const consulta = matchMedia('(prefers-reduced-motion: reduce)');
    const mirar = () => (quieto = consulta.matches);
    mirar();
    consulta.addEventListener('change', mirar);
    return () => consulta.removeEventListener('change', mirar);
  });

  $effect(() => {
    // Cambia al llevar la ventana a otro monitor o al ampliar la interfaz.
    const consulta = matchMedia(`(resolution: ${densidad}dppx)`);
    const mirar = () => (densidad = devicePixelRatio);
    mirar();
    consulta.addEventListener('change', mirar);
    return () => consulta.removeEventListener('change', mirar);
  });

  const ahora = () => performance.now() / 1000;
  const nacio = ahora();
  let [empezo, callo, cuenta] = [nacio, nacio, 0];

  $effect(() => {
    void frase;
    empezo = ahora();
    dicho = 0;
    cuenta += 1;
  });

  $effect(() => {
    if (sonando) {
      // Al seguir tras una pausa, la frase continúa por donde iba.
      untrack(() => {
        empezo = ahora() - dicho * duracionDe(frase, velocidad);
      });
    } else callo = ahora();
  });

  const encuadre = $derived(
    ancho < 8 || alto < 8 ? null : encuadrar(ancho * densidad, alto * densidad)
  );
  const escena = $derived.by(() => {
    if (!encuadre) return null;
    return new Escena(
      { look: lookDe(escenario), sala: escenario.sala, asiento: escenario.asiento, libro },
      encuadre.planta
    );
  });

  $effect(() => {
    const [e, l, calma, lupa] = [escena, lienzo, quieto, encuadre?.lupa];
    // La voz y la frase lo vuelven a poner en marcha si se había dormido.
    void [sonando, frase];
    const ctx = l?.getContext('2d');
    if (!e || !l || !lupa || !ctx) return;
    l.width = e.planta.w * lupa.veces;
    l.height = e.planta.h * lupa.veces;
    let pedido = 0;
    let ultimo = -1;
    // Darle medida al lienzo lo borra, aunque el dibujo sea el mismo.
    let vacio = true;

    const pintar = () => {
      const t = ahora();
      const dura = duracionDe(frase, velocidad);
      const va = avance ?? (t - empezo) / dura;
      if (sonando) dicho = Math.min(1, Math.max(0, va));
      const callado = sonando ? 0 : t - callo;
      const gesto = gestoDe(
        { t: t - nacio, frase, enFrase: va * dura, dura, sonando, callado, cuenta },
        calma
      );
      const cambia = lupa.ampliar(e.pintar(gesto, calma ? 0 : t - nacio, sonando));
      if (cambia || vacio) ctx.putImageData(lupa.datos, 0, 0);
      vacio = false;
      return callado < QUIETO_A;
    };

    const vuelta = (ms: number) => {
      const n = Math.floor((ms / 1000) * POR_SEGUNDO);
      if (n !== ultimo) {
        ultimo = n;
        // Oculta no se pinta, y dormido ya no cambia nada.
        if (!document.hidden && !untrack(pintar)) return;
      }
      pedido = requestAnimationFrame(vuelta);
    };
    if (calma && !sonando) untrack(pintar);
    else pedido = requestAnimationFrame(vuelta);
    return () => cancelAnimationFrame(pedido);
  });

  /** En pequeño, lo que cabe en dos renglones: la franja no cambia de alto entre frases. */
  const caben = $derived(
    pequeno ? Math.min(110, Math.max(24, Math.floor((ancho - 26) / 3.2) - 8)) : undefined
  );
  const globo = $derived(enElGlobo(frase, dicho, caben));
</script>

<div class="nb-narrador" data-pequeno={pequeno || undefined} aria-hidden="true">
  <div class="nb-narrador-sala" bind:clientWidth={ancho} bind:clientHeight={alto}>
    <canvas
      bind:this={lienzo}
      style:width="{((encuadre?.planta.w ?? 0) * (encuadre?.lado ?? 1)) / densidad}px"
      style:height="{((encuadre?.planta.h ?? 0) * (encuadre?.lado ?? 1)) / densidad}px"
    ></canvas>
  </div>
  {#if escenario.globo && (globo.texto || pequeno)}
    <div
      class="nb-narrador-voz"
      style:--cabeza="{escena ? sobreLaCabeza(escena.planta) * 100 : 70}%"
    >
      <p class="nb-narrador-globo">
        <!-- Lo que falta ocupa su sitio sin verse: el globo no crece a saltos. -->
        <span>{globo.texto.slice(0, globo.vistas)}</span><span class="nb-narrador-falta"
          >{globo.texto.slice(globo.vistas)}</span
        >
      </p>
    </div>
  {/if}
</div>

<style>
  .nb-narrador {
    position: relative;
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    user-select: none;
  }

  .nb-narrador-sala {
    position: relative;
    flex: 1 1 auto;
    min-height: 0;
    overflow: hidden;
  }

  /* A su medida justa: cada punto, un número entero de píxeles de pantalla. */
  canvas {
    position: absolute;
    top: 0;
    left: 0;
    image-rendering: pixelated;
  }

  /* El globo se apoya sobre la cabeza y crece hacia arriba. */
  .nb-narrador-voz {
    position: absolute;
    inset: var(--nb-space-3) var(--nb-space-4) var(--cabeza);
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  /* El cuadro de diálogo de un juego: borde doble, esquinas rectas y su pico. */
  .nb-narrador-globo {
    position: relative;
    max-width: 34rem;
    margin: auto 0 0;
    padding: var(--nb-space-3) var(--nb-space-4);
    border: 3px solid var(--m3c-on-surface);
    background: var(--m3c-surface-container-lowest);
    box-shadow:
      inset 0 0 0 3px var(--m3c-surface-container-lowest),
      inset 0 0 0 4px var(--m3c-outline-variant),
      0 4px 0 var(--nb-librero-sombra);
    color: var(--m3c-on-surface);
    font-family: var(--nb-font-lectura);
    font-size: var(--nb-text-lg);
    line-height: 1.45;
  }

  .nb-narrador-globo::after {
    content: '';
    position: absolute;
    top: 100%;
    left: 50%;
    width: 18px;
    height: 14px;
    background: var(--m3c-on-surface);
    clip-path: polygon(0 0, 100% 0, 34% 100%);
  }

  .nb-narrador-falta {
    visibility: hidden;
  }

  .nb-narrador[data-pequeno] .nb-narrador-voz {
    position: static;
  }

  .nb-narrador[data-pequeno] .nb-narrador-globo {
    width: 100%;
    min-height: calc(2 * 1.45em + 2 * var(--nb-space-2) + 2px);
    box-sizing: border-box;
    padding: var(--nb-space-2) var(--nb-space-3);
    border-width: 0;
    border-top: 2px solid var(--m3c-outline);
    box-shadow: none;
    font-size: var(--nb-text-sm);
  }

  .nb-narrador[data-pequeno] .nb-narrador-globo::after {
    display: none;
  }
</style>
