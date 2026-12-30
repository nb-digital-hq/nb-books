<!--
  @component
  Hoy: qué toca repasar, los retos y lo que se lleva andado.

  Contrato: ADR-013 (cuarta enmienda). **Sin presión**: un día sin repasar es un
  hueco en la gráfica y nada más; no hay días seguidos, ni metas, ni avisos.
-->
<script lang="ts">
  import { onMount, untrack } from 'svelte';

  import { studyChallenges, studyProgress } from '$core/ipc';
  import type { Challenge, Locator, StudyProgress } from '$lib/bindings';
  import { minutosDeRepaso } from '$lib/estudio/sesion';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_PRACTICA } from '$lib/i18n/locales/practica';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import EmptyState from '../vistas/EmptyState.svelte';
  import CrearTarjeta from './CrearTarjeta.svelte';
  import Retos from './Retos.svelte';
  import SesionDeRepaso from './SesionDeRepaso.svelte';

  interface Props {
    /** Qué se ve. Lo sabe Estudio, que en una sesión esconde lo demás. */
    modo?: 'resumen' | 'sesion' | 'retos';
    alAbrirFuente: (fileId: string, locator: Locator) => void;
    /** Cambió el número de tarjetas. */
    alCambiar?: () => void;
  }

  let { modo = $bindable('resumen'), alAbrirFuente, alCambiar }: Props = $props();

  const t = $derived(TEXTOS_DE_PRACTICA[idioma()]);
  const numeros = $derived(new Intl.NumberFormat(idioma()));
  const diaLargo = $derived(
    new Intl.DateTimeFormat(idioma(), {
      weekday: 'long',
      day: 'numeric',
      month: 'long',
      timeZone: 'UTC'
    })
  );
  const diaCorto = $derived(
    new Intl.DateTimeFormat(idioma(), { weekday: 'short', timeZone: 'UTC' })
  );
  const fechaCorta = $derived(
    new Intl.DateTimeFormat(idioma(), { day: 'numeric', month: 'short', timeZone: 'UTC' })
  );

  let progreso = $state.raw<StudyProgress | null>(null);
  let retos = $state.raw<readonly Challenge[]>([]);
  let fallo = $state(false);
  let creando = $state(false);

  /** `AAAA-MM-DD` como fecha UTC, para que la zona no la mueva un día. */
  const comoFecha = (iso: string) => new Date(`${iso}T00:00:00Z`);

  async function leer() {
    try {
      progreso = await studyProgress();
      fallo = false;
    } catch {
      fallo = true;
    }
  }

  async function pedirRetos() {
    try {
      retos = await studyChallenges(crypto.getRandomValues(new Uint32Array(1))[0] ?? 1, 10);
    } catch {
      retos = [];
    }
  }

  onMount(() => {
    void pedirRetos();
    return () => (modo = 'resumen');
  });

  // Al volver de una sesión, lo que toca y la gráfica han cambiado.
  $effect(() => {
    if (modo === 'resumen') untrack(() => void leer());
  });

  function salir() {
    if (modo === 'retos') void pedirRetos();
    modo = 'resumen';
    alCambiar?.();
  }

  const total = $derived(progreso ? progreso.fresh + progreso.learning + progreso.known : 0);
  const repasos = $derived(progreso?.days.reduce((n, d) => n + d.reviews, 0) ?? 0);
  const recordados = $derived(progreso?.days.reduce((n, d) => n + d.remembered, 0) ?? 0);
  const maximoDia = $derived(Math.max(1, ...(progreso?.days.map((d) => d.reviews) ?? [])));
  const maximoPorVenir = $derived(Math.max(1, ...(progreso?.upcoming.map((d) => d.cards) ?? [])));
  const reparto = $derived(
    progreso
      ? ([
          ['sabidas', progreso.known],
          ['aprendiendo', progreso.learning],
          ['nuevas', progreso.fresh]
        ] as const)
      : []
  );
</script>

{#if modo === 'sesion'}
  <SesionDeRepaso
    alSalir={salir}
    alPracticar={retos.length > 0 ? () => (modo = 'retos') : undefined}
    {alAbrirFuente}
  />
{:else if modo === 'retos'}
  <Retos primeros={retos} alSalir={salir} {alAbrirFuente} />
{:else if fallo && !progreso}
  <EmptyState icono="advertencia" mensaje={t.noCarga}>
    {#snippet accion()}<Button onclick={() => void leer()}>{t.reintentar}</Button>{/snippet}
  </EmptyState>
{:else if progreso}
  <div class="nb-hoy">
    <section class="nb-hoy-repaso" aria-labelledby="nb-hoy-titulo">
      <div class="nb-hoy-texto">
        <p class="nb-hoy-rotulo">{t.hoy}</p>
        <h2 id="nb-hoy-titulo">
          {#if total === 0}
            {t.sinTarjetas}
          {:else if progreso.due === 0}
            {t.alDia}
          {:else if progreso.due === 1}
            {t.tocanUna}
          {:else}
            {t.tocan.replace('{n}', numeros.format(progreso.due))}
          {/if}
        </h2>
        <p>
          {#if total === 0}
            {t.sinTarjetasDetalle}
          {:else if progreso.due === 0}
            {t.alDiaDetalle}
          {:else if minutosDeRepaso(progreso.due) === 1}
            {t.tardanUno}
          {:else}
            {t.tardan.replace('{n}', numeros.format(minutosDeRepaso(progreso.due)))}
          {/if}
        </p>
      </div>
      <div class="nb-hoy-acciones">
        {#if progreso.due > 0}
          <Button variante="primario" onclick={() => (modo = 'sesion')}>
            <Icon nombre="reproducir" tamano={18} />
            {t.empezar}
          </Button>
        {/if}
        <Button variante={total === 0 ? 'primario' : 'secundario'} onclick={() => (creando = true)}>
          <Icon nombre="mas" tamano={18} />
          {t.nuevaTarjeta}
        </Button>
      </div>
    </section>

    <section class="nb-hoy-tarjeta nb-hoy-retos" aria-labelledby="nb-hoy-retos">
      <span class="nb-hoy-icono"><Icon nombre="descubrir" tamano={24} /></span>
      <div class="nb-hoy-texto">
        <h3 id="nb-hoy-retos">{t.retos}</h3>
        <p>{retos.length > 0 ? t.retosDetalle : t.retosVacio}</p>
      </div>
      {#if retos.length > 0}
        <Button onclick={() => (modo = 'retos')}>{t.practicar}</Button>
      {/if}
    </section>

    {#if total > 0}
      <section class="nb-hoy-tarjeta" aria-labelledby="nb-hoy-progreso">
        <h3 id="nb-hoy-progreso">{t.progreso}</h3>
        <div class="nb-hoy-reparto" aria-hidden="true">
          {#each reparto as [clave, n] (clave)}
            {#if n > 0}<span data-parte={clave} style:flex-grow={n}></span>{/if}
          {/each}
        </div>
        <ul class="nb-hoy-leyenda">
          {#each reparto as [clave, n] (clave)}
            <li>
              <span class="nb-hoy-punto" data-parte={clave}></span>
              {t[clave]} <strong>{numeros.format(n)}</strong>
            </li>
          {/each}
        </ul>
      </section>

      <div class="nb-hoy-pareja">
        <section class="nb-hoy-tarjeta" aria-labelledby="nb-hoy-mes">
          <div class="nb-hoy-texto">
            <h3 id="nb-hoy-mes">{t.repasosMes}</h3>
            <p>
              {repasos === 0
                ? t.repasosMesVacio
                : repasos === 1
                  ? recordados === 1
                    ? t.repasosMesUno
                    : t.repasosMesUnoNo
                  : t.repasosMesDetalle
                      .replace('{n}', numeros.format(repasos))
                      .replace('{p}', numeros.format(Math.round((recordados / repasos) * 100)))}
            </p>
          </div>
          <ol class="nb-hoy-dias" aria-label={t.repasosMes}>
            {#each progreso.days as dia, i (dia.date)}
              {@const etiqueta = t.repasosDia
                .replace('{dia}', diaLargo.format(comoFecha(dia.date)))
                .replace('{n}', numeros.format(dia.reviews))}
              <li title={etiqueta} aria-label={etiqueta}>
                <span
                  data-vacia={dia.reviews === 0}
                  data-hoy={i === progreso.days.length - 1}
                  style:height={dia.reviews > 0
                    ? `${Math.max(6, (dia.reviews / maximoDia) * 100)}%`
                    : undefined}
                ></span>
              </li>
            {/each}
          </ol>
          <div class="nb-hoy-eje" aria-hidden="true">
            <span>{fechaCorta.format(comoFecha(progreso.days[0]?.date ?? '1970-01-01'))}</span>
            <span>{t.ejeHoy}</span>
          </div>
        </section>

        <section class="nb-hoy-tarjeta" aria-labelledby="nb-hoy-semana">
          <div class="nb-hoy-texto">
            <h3 id="nb-hoy-semana">{t.porVenir}</h3>
            <p>{t.porVenirDetalle}</p>
          </div>
          <ol class="nb-hoy-semana">
            {#each progreso.upcoming as dia, i (dia.date)}
              <li
                aria-label={t.tarjetasDia
                  .replace('{dia}', diaLargo.format(comoFecha(dia.date)))
                  .replace('{n}', numeros.format(dia.cards))}
              >
                <span>{i === 0 ? t.ejeHoy : diaCorto.format(comoFecha(dia.date))}</span>
                <span class="nb-hoy-carril"
                  ><span style:width="{(dia.cards / maximoPorVenir) * 100}%"></span></span
                >
                <span>{numeros.format(dia.cards)}</span>
              </li>
            {/each}
          </ol>
        </section>
      </div>
    {/if}
  </div>

  <CrearTarjeta
    abierto={creando}
    cerrar={() => (creando = false)}
    alCrear={() => {
      void leer();
      alCambiar?.();
    }}
  />
{/if}

<style>
  .nb-hoy {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
  }

  h2,
  h3,
  p,
  ol,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  h3 {
    font-size: var(--nb-text-md);
    font-weight: 600;
  }

  .nb-hoy-texto {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    min-width: 0;
  }

  .nb-hoy-texto p {
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-hoy-repaso {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-5);
    padding: var(--nb-space-6);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-hero);
    background: linear-gradient(110deg, var(--nb-velo), var(--m3c-surface-container) 80%);
    box-shadow: var(--nb-sombra-tarjeta);
  }

  .nb-hoy-repaso h2 {
    font-family: var(--nb-font-display);
    font-size: var(--nb-text-2xl);
    font-weight: 500;
    line-height: 1.2;
    color: var(--m3c-on-surface);
  }

  .nb-hoy-texto .nb-hoy-rotulo {
    font-weight: 600;
    color: var(--m3c-on-surface-variant);
  }

  .nb-hoy-repaso .nb-hoy-texto,
  .nb-hoy-retos .nb-hoy-texto {
    flex: 1 1 16rem;
  }

  .nb-hoy-acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
  }

  .nb-hoy-tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
    min-width: 0;
    padding: var(--nb-space-5);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-low);
    box-shadow: var(--nb-sombra-tarjeta);
  }

  .nb-hoy-retos {
    flex-flow: row wrap;
    align-items: center;
  }

  .nb-hoy-icono {
    display: grid;
    place-items: center;
    width: 3rem;
    height: 3rem;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .nb-hoy-reparto {
    display: flex;
    gap: 2px;
    height: 0.75rem;
    overflow: hidden;
    border-radius: var(--nb-radius-full);
  }

  .nb-hoy-reparto > span {
    min-width: 4px;
  }

  [data-parte='sabidas'] {
    background: var(--m3c-primary);
  }

  [data-parte='aprendiendo'] {
    background: color-mix(in srgb, var(--m3c-primary) 50%, transparent);
  }

  [data-parte='nuevas'] {
    background: color-mix(in srgb, var(--m3c-on-surface) 18%, transparent);
  }

  .nb-hoy-leyenda {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2) var(--nb-space-5);
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-hoy-leyenda li {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
  }

  .nb-hoy-leyenda strong {
    color: var(--m3c-on-surface);
    font-variant-numeric: tabular-nums;
  }

  .nb-hoy-punto {
    width: 0.625rem;
    height: 0.625rem;
    border-radius: var(--nb-radius-full);
  }

  .nb-hoy-pareja {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--nb-space-4);
  }

  @container (min-width: 44rem) {
    .nb-hoy-pareja {
      grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    }
  }

  .nb-hoy-dias {
    display: grid;
    flex: 1;
    grid-template-columns: repeat(28, minmax(0, 1fr));
    align-items: end;
    gap: var(--nb-space-1);
    min-height: 8rem;
  }

  .nb-hoy-dias li {
    display: flex;
    align-items: flex-end;
    height: 100%;
  }

  .nb-hoy-dias span {
    display: block;
    width: 100%;
    border-radius: var(--nb-radius-xs) var(--nb-radius-xs) 0 0;
    background: color-mix(in srgb, var(--m3c-primary) 55%, transparent);
  }

  .nb-hoy-dias li:hover span,
  .nb-hoy-dias span[data-hoy='true'] {
    background: var(--m3c-primary);
  }

  .nb-hoy-dias span[data-vacia='true'] {
    height: 2px;
  }

  .nb-hoy-dias span[data-vacia='true'],
  .nb-hoy-dias li:hover span[data-vacia='true'] {
    background: var(--m3c-surface-container-highest);
  }

  .nb-hoy-eje {
    display: flex;
    justify-content: space-between;
    margin-top: calc(-1 * var(--nb-space-3));
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-hoy-semana {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    font-size: var(--nb-text-sm);
    font-variant-numeric: tabular-nums;
  }

  .nb-hoy-semana li {
    display: grid;
    grid-template-columns: 3rem minmax(0, 1fr) 2.5rem;
    align-items: center;
    gap: var(--nb-space-3);
  }

  .nb-hoy-semana li > span:last-child {
    text-align: right;
  }

  .nb-hoy-carril {
    height: 8px;
    overflow: hidden;
    border-radius: var(--nb-radius-full);
    background: color-mix(in srgb, var(--m3c-on-surface) 8%, transparent);
  }

  .nb-hoy-carril > span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--m3c-primary);
  }
</style>
