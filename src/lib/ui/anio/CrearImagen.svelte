<!--
  @component
  La imagen de «Tu año»: se ve antes de guardarla, y se elige qué lleva.

  Un año leído dice cosas de quien lee, así que nada sale sin verse: lo que hay en la
  vista previa es exactamente lo que se guarda, y no lleva el nombre de la persona.
-->
<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { saveYearImage } from '$core/ipc/lector';
  import { versionDePortada } from '$core/portadas.svelte';
  import type { ReadingYear } from '$lib/bindings';
  import { idioma, mensajeDeError } from '$lib/i18n';
  import { TEXTOS_DEL_ANIO } from '$lib/i18n/locales/anio';
  import { onDestroy } from 'svelte';

  import { notificar } from '../avisos.svelte';
  import Button from '../Button.svelte';
  import Dialogo from '../Dialogo.svelte';
  import MenuSelector from '../MenuSelector.svelte';
  import Switch from '../Switch.svelte';
  import type { Casilla } from './calendario';
  import { aspectoDelTema, dibujar, type Formato, MEDIDAS } from './imagen';

  interface Props {
    datos: ReadingYear;
    casillas: readonly Casilla[];
    cifra: { cifra: string; detalle: string };
    datosDelPie: readonly { valor: string; nombre: string }[];
    alCerrar: () => void;
  }

  let { datos, casillas, cifra, datosDelPie, alCerrar }: Props = $props();

  const t = $derived(TEXTOS_DEL_ANIO[idioma()]);
  let formato = $state<Formato>('vertical');
  let conFrase = $state(true);
  let conPortadas = $state(true);
  let lienzo: HTMLCanvasElement | undefined = $state();
  let portadas = $state.raw<readonly ImageBitmap[] | null>(null);
  let guardando = $state(false);

  const titulo = $derived(t.miAnio.replace('{anio}', String(datos.year)));
  const hayPortadas = $derived(datos.finishedBooks.some((l) => l.hasCover));

  /** Las portadas de lo terminado. Una que falle se salta: no hay imagen que perder. */
  async function traerPortadas(): Promise<ImageBitmap[]> {
    const traidas = await Promise.all(
      datos.finishedBooks
        .filter((l) => l.hasCover)
        .map(async (l) => {
          try {
            const respuesta = await fetch(
              urlPortada('libro', l.editionId, 400, versionDePortada(l.editionId))
            );
            return respuesta.status === 200
              ? await createImageBitmap(await respuesta.blob())
              : null;
          } catch {
            return null;
          }
        })
    );
    return traidas.filter((i) => i !== null);
  }

  let cerrado = false;
  // Las letras del tema tienen que estar cargadas: el lienzo no espera por ellas.
  void Promise.all([traerPortadas(), document.fonts.ready]).then(([traidas]) => {
    if (cerrado) for (const imagen of traidas) imagen.close();
    else portadas = traidas;
  });
  onDestroy(() => {
    cerrado = true;
    for (const imagen of portadas ?? []) imagen.close();
  });

  $effect(() => {
    const ctx = lienzo?.getContext('2d');
    if (!lienzo || !ctx || !portadas) return;
    lienzo.width = MEDIDAS[formato].ancho;
    lienzo.height = MEDIDAS[formato].alto;
    dibujar(
      ctx,
      formato,
      {
        titulo,
        cifra: cifra.cifra,
        cifraDetalle: cifra.detalle,
        datos: datosDelPie,
        casillas,
        portadas: conPortadas ? portadas : [],
        frase:
          conFrase && datos.quote
            ? {
                texto: datos.quote.text,
                de: [datos.quote.title, datos.quote.authors].filter(Boolean).join(' · ')
              }
            : null
      },
      aspectoDelTema(document.documentElement)
    );
  });

  async function guardar() {
    if (!lienzo || guardando) return;
    guardando = true;
    try {
      const bytes = await new Promise<Blob | null>((listo) =>
        lienzo?.toBlob(listo, 'image/png')
      ).then((blob) => blob?.arrayBuffer());
      if (!bytes) {
        notificar.error(t.noImagen);
        return;
      }
      const nombre = `${t.archivo.replace('{anio}', String(datos.year))}.png`;
      if (await saveYearImage(new Uint8Array(bytes), nombre, t.guardar)) {
        notificar.exito(t.guardada);
        alCerrar();
      }
    } catch (error) {
      notificar.error(mensajeDeError(error));
    } finally {
      guardando = false;
    }
  }
</script>

<Dialogo titulo={t.imagenTitulo} abierto cerrar={alCerrar} etiquetaCerrar={t.cerrar}>
  <div class="nb-crear-imagen">
    <canvas
      bind:this={lienzo}
      width={MEDIDAS[formato].ancho}
      height={MEDIDAS[formato].alto}
      data-formato={formato}
      aria-label={titulo}
    ></canvas>
    <div class="nb-crear-opciones">
      <MenuSelector
        opciones={[
          { valor: 'vertical', etiqueta: t.vertical },
          { valor: 'cuadrada', etiqueta: t.cuadrada }
        ]}
        valor={formato}
        rotulo={t.formato}
        ariaLabel={t.formato}
        onchange={(valor: Formato) => (formato = valor)}
      />
      {#if hayPortadas}
        <div class="nb-crear-opcion">
          <span>{t.conPortadas}</span>
          <Switch
            etiqueta={t.conPortadas}
            activo={conPortadas}
            alCambiar={(v) => (conPortadas = v)}
          />
        </div>
      {/if}
      {#if datos.quote}
        <div class="nb-crear-opcion">
          <span>{t.conFrase}</span>
          <Switch etiqueta={t.conFrase} activo={conFrase} alCambiar={(v) => (conFrase = v)} />
        </div>
      {/if}
      <p>{t.imagenDetalle}</p>
      <Button
        variante="primario"
        deshabilitado={!portadas || guardando}
        onclick={() => void guardar()}>{portadas ? t.guardar : t.componiendo}</Button
      >
    </div>
  </div>
</Dialogo>

<style>
  .nb-crear-imagen {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--nb-space-5);
  }

  .nb-crear-imagen canvas {
    width: auto;
    max-width: 100%;
    height: min(34rem, calc(100dvh - 12rem));
    border-radius: var(--nb-radius-md);
    box-shadow: var(--nb-sombra-tarjeta);
  }

  .nb-crear-imagen canvas[data-formato='cuadrada'] {
    height: min(22rem, calc(100dvh - 12rem));
  }

  .nb-crear-opciones {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--nb-space-4);
    min-width: 13rem;
  }

  .nb-crear-opcion {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-3);
  }

  .nb-crear-opciones p {
    margin: 0;
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }
</style>
