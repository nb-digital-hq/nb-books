<!--
  @component
  La barra de abajo mientras hay un audiolibro: qué suena, los mandos y el
  temporizador. Ocupa el sitio de `BarraLectura` y tiene su misma forma; en el
  lector manda la de lectura.

  Contrato: ADR-013 (enmienda del 2026-12-28).
-->
<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_AUDIOLIBROS } from '$lib/i18n/locales/audiolibros';
  import {
    MINUTOS_DE_SUENO,
    reloj,
    type Sueno,
    tituloDeCapitulo,
    VELOCIDADES
  } from '$lib/voz/audiolibro';
  import { audiolibro as a } from '$lib/voz/audiolibro.svelte';

  import Icon from '../Icon.svelte';
  import MenuSelector from '../MenuSelector.svelte';
  import { popup } from '../popup';
  import Range from '../Range.svelte';
  import Cover from '../vistas/Cover.svelte';

  let { alAbrirVista }: { alAbrirVista: () => void } = $props();

  const t = $derived(TEXTOS_DE_AUDIOLIBROS[idioma()]);
  const cifra = $derived(new Intl.NumberFormat(idioma(), { maximumFractionDigits: 2 }));

  const titulo = $derived(a.ficha?.title ?? a.libro?.title ?? '');
  const detalle = $derived(
    a.capitulo
      ? tituloDeCapitulo(a.capitulo.title)
      : a.libro && !a.libro.whole
        ? a.libro.title
        : (a.ficha?.authors ?? '')
  );
  const hayCapitulos = $derived((a.libro?.chapters.length ?? 0) > 1);

  const velocidades = $derived(
    VELOCIDADES.map((v) => ({ valor: v as number, etiqueta: `${cifra.format(v)}x` }))
  );

  let botonSueno = $state<HTMLButtonElement | null>(null);
  let menuSueno = $state<HTMLDivElement | null>(null);
  let suenoAbierto = $state(false);

  function dormir(modo: Sueno | null) {
    a.dormir(modo);
    menuSueno?.hidePopover();
    botonSueno?.focus();
  }

  const esSueno = (modo: Sueno) =>
    a.sueno?.tipo === modo.tipo &&
    (a.sueno.tipo !== 'minutos' || modo.tipo !== 'minutos' || a.sueno.minutos === modo.minutos);

  const suenos = $derived<{ modo: Sueno; etiqueta: string }[]>([
    ...MINUTOS_DE_SUENO.map((minutos) => ({
      modo: { tipo: 'minutos' as const, minutos },
      etiqueta: t.suenoMinutos.replace('{n}', String(minutos))
    })),
    ...(a.capitulo ? [{ modo: { tipo: 'capitulo' as const }, etiqueta: t.suenoCapitulo }] : [])
  ]);
</script>

{#if a.libro}
  <section class="nb-barra-audio" aria-label={t.region}>
    <button type="button" class="nb-identidad" title={t.abrirVista} onclick={alAbrirVista}>
      <Cover
        {titulo}
        imagen={a.ficha?.coverPath
          ? urlPortada('libro', a.libro.editionId, 96, versionDePortada(a.libro.editionId))
          : null}
        ancho={38}
      />
      <span class="nb-meta">
        <span class="nb-titulo">{titulo}</span>
        <span class="nb-detalle">{detalle}</span>
      </span>
    </button>

    <div class="nb-centro">
      <div class="nb-controles">
        <button
          type="button"
          class="nb-boton-barra"
          disabled={!hayCapitulos}
          aria-label={t.capituloAnterior}
          title={t.capituloAnterior}
          onclick={() => a.cambiarCapitulo(-1)}><Icon nombre="anterior" tamano={18} /></button
        >
        <button
          type="button"
          class="nb-boton-barra"
          aria-label={t.retroceder}
          title={t.retroceder}
          onclick={() => a.saltar(-15)}><Icon nombre="retroceder" tamano={20} /></button
        >
        <button
          type="button"
          class="nb-boton-barra nb-principal"
          aria-label={a.sonando ? t.pausar : t.reproducir}
          title={a.sonando ? t.pausar : t.reproducir}
          onclick={() => a.alternar()}
          ><Icon nombre={a.sonando ? 'pausa' : 'reproducir'} tamano={18} /></button
        >
        <button
          type="button"
          class="nb-boton-barra"
          aria-label={t.saltar}
          title={t.saltar}
          onclick={() => a.saltar(30)}><Icon nombre="saltar" tamano={20} /></button
        >
        <button
          type="button"
          class="nb-boton-barra"
          disabled={!hayCapitulos}
          aria-label={t.capituloSiguiente}
          title={t.capituloSiguiente}
          onclick={() => a.cambiarCapitulo(1)}><Icon nombre="siguiente" tamano={18} /></button
        >
      </div>
      <div class="nb-tiempo">
        <span>{reloj(a.ms)}</span>
        <Range
          etiqueta={t.posicion}
          valor={Math.round(a.ms / 1000)}
          minimo={0}
          maximo={Math.max(1, Math.round(a.libro.durationMs / 1000))}
          alCambiar={(s) => a.irA(s * 1000)}
        />
        <span>{reloj(a.libro.durationMs)}</span>
      </div>
    </div>

    <div class="nb-acciones">
      <MenuSelector
        opciones={velocidades}
        valor={a.velocidad}
        onchange={(v) => a.fijarVelocidad(v)}
        ariaLabel={t.velocidad}
        compacto
        alineacion="derecha"
      />
      <button
        type="button"
        class="nb-sueno"
        class:nb-sueno-puesto={a.sueno !== null}
        bind:this={botonSueno}
        aria-label={a.quedaDeSueno === null
          ? t.sueno
          : `${t.sueno}: ${t.suenoQueda.replace('{t}', reloj(a.quedaDeSueno))}`}
        title={t.sueno}
        aria-haspopup="menu"
        aria-expanded={suenoAbierto}
        onclick={() => menuSueno?.togglePopover()}
      >
        <Icon nombre="luna" tamano={18} />
        {#if a.quedaDeSueno !== null}<span>{reloj(a.quedaDeSueno)}</span>{/if}
      </button>
      <div
        class="nb-menu-sueno"
        popover="auto"
        role="menu"
        aria-label={t.sueno}
        use:popup={{ ancla: () => botonSueno, alineacion: () => 'derecha' }}
        bind:this={menuSueno}
        ontoggle={(e) => (suenoAbierto = e.newState === 'open')}
      >
        {#if suenoAbierto}
          <div class="nb-menu-sueno-lista">
            {#each suenos as opcion (opcion.etiqueta)}
              <button
                type="button"
                role="menuitemradio"
                aria-checked={esSueno(opcion.modo)}
                onclick={() => dormir(opcion.modo)}
              >
                {opcion.etiqueta}
                {#if esSueno(opcion.modo)}<Icon nombre="comprobado" tamano={14} />{/if}
              </button>
            {/each}
            {#if a.sueno}
              <button type="button" role="menuitem" onclick={() => dormir(null)}>
                {t.suenoQuitar}
              </button>
            {/if}
          </div>
        {/if}
      </div>
      <button
        type="button"
        class="nb-boton-barra"
        aria-label={t.cerrar}
        title={t.cerrar}
        onclick={() => a.cerrar()}><Icon nombre="cerrar" tamano={18} /></button
      >
    </div>
  </section>
{/if}

<style>
  .nb-barra-audio {
    display: grid;
    /* Los lados crecen antes que el recorrido: con un mínimo fijo, el título se cortaba
       teniendo sitio. */
    grid-template-columns:
      minmax(clamp(11rem, 28%, 18rem), 1fr) minmax(14rem, 38rem)
      minmax(clamp(11rem, 28%, 18rem), 1fr);
    align-items: center;
    gap: var(--nb-space-4);
    min-height: var(--nb-barra-lectura-alto);
    padding: 0 var(--nb-space-4);
    background: var(--m3c-surface-container-low);
    border-top: 1px solid var(--m3c-outline-variant);
    color: var(--m3c-on-surface);
  }

  .nb-identidad {
    display: flex;
    align-items: center;
    justify-self: start;
    gap: var(--nb-space-3);
    min-width: 0;
    max-width: 100%;
    padding: 0;
    border: none;
    border-radius: var(--nb-radius-md);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-identidad:hover {
    background: var(--m3c-surface-container-high);
  }

  .nb-meta {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .nb-titulo,
  .nb-detalle {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .nb-titulo {
    font-size: var(--nb-text-md);
    font-weight: 600;
  }

  .nb-detalle {
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-centro {
    display: flex;
    flex-direction: column;
    align-items: center;
    min-width: 0;
  }

  .nb-controles,
  .nb-acciones {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
  }

  .nb-acciones {
    justify-self: end;
    min-width: 0;
  }

  .nb-tiempo {
    display: grid;
    grid-template-columns: 4rem minmax(0, 1fr) 4rem;
    align-items: center;
    gap: var(--nb-space-2);
    width: 100%;
    font-size: var(--nb-text-xs);
    font-variant-numeric: tabular-nums;
    color: var(--m3c-on-surface-variant);
  }

  .nb-tiempo > span:first-child {
    text-align: right;
  }

  .nb-boton-barra {
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 2.25rem;
    height: 2.25rem;
    padding: 0;
    border: none;
    border-radius: var(--nb-radio-control);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
    transition:
      background var(--nb-motion-fast) var(--nb-easing),
      color var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-boton-barra:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .nb-boton-barra:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .nb-sueno {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--nb-space-2);
    min-width: 2.25rem;
    height: 2.25rem;
    padding: 0 var(--nb-space-2);
    border: none;
    border-radius: var(--nb-radio-control);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-sueno:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .nb-sueno-puesto {
    padding: 0 var(--nb-space-3);
  }

  .nb-sueno-puesto,
  .nb-sueno-puesto:hover {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .nb-menu-sueno {
    position: fixed;
    inset: auto;
    margin: 0;
    padding: 0;
    border: none;
    background: transparent;
    overflow: visible;
  }

  .nb-menu-sueno-lista {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 20rem;
    overflow-y: auto;
    padding: var(--nb-space-2);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--m3-elevation-2);
  }

  .nb-menu-sueno-lista button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-3);
    padding: var(--nb-space-2) var(--nb-space-3);
    border: none;
    border-radius: var(--nb-radius-sm);
    background: transparent;
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    white-space: nowrap;
    text-align: left;
    cursor: pointer;
  }

  .nb-menu-sueno-lista button:hover,
  .nb-menu-sueno-lista button:focus-visible {
    background: var(--m3c-surface-container-highest);
  }

  .nb-principal {
    width: 2.75rem;
    height: 2.75rem;
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }

  .nb-principal:hover:not(:disabled) {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  /* Ventana mínima: el título cede, y la portada sigue llevando al libro. */
  :global([data-ancho='compacto']) .nb-barra-audio {
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: var(--nb-space-2);
    padding: 0 var(--nb-space-3);
  }

  :global([data-ancho='compacto']) .nb-meta {
    display: none;
  }
</style>
