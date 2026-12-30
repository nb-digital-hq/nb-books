<!--
  @component
  Tu año de lectura: los días en que se leyó, lo que se terminó, con qué y con quién
  se pasó más tiempo, y una imagen para guardar.

  Cuenta lo que pasó. No compara con otros años, no pone metas y no dice que se podría
  haber leído más: es un recuerdo, no una nota.

  Contrato: ADR-013, quinta enmienda, y `src-tauri/src/anio.rs`.
-->
<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { readingYear } from '$core/ipc/lector';
  import { versionDePortada } from '$core/portadas.svelte';
  import type { ReadingYear, YearBook } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DEL_ANIO } from '$lib/i18n/locales/anio';
  import { onMount } from 'svelte';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import IconButton from '../IconButton.svelte';
  import MenuSelector from '../MenuSelector.svelte';
  import Spinner from '../Spinner.svelte';
  import Cover from '../vistas/Cover.svelte';
  import { casillas, comoFecha, meses } from './calendario';
  import CrearImagen from './CrearImagen.svelte';

  interface Props {
    /** El año con el que se abre, o nulo para el más reciente con lectura. */
    inicial?: number | null;
    /** Minutos en el formato del perfil: «41 h 20 min». */
    duracion: (minutos: number) => string;
    alVolver: () => void;
    alAbrirAutor?: (nombre: string) => void;
  }

  let { inicial = null, duracion, alVolver, alAbrirAutor }: Props = $props();

  const t = $derived(TEXTOS_DEL_ANIO[idioma()]);
  const cifra = $derived(new Intl.NumberFormat(idioma()));
  const diaLargo = $derived(
    new Intl.DateTimeFormat(idioma(), { day: 'numeric', month: 'long', timeZone: 'UTC' })
  );
  const mesCorto = $derived(new Intl.DateTimeFormat(idioma(), { month: 'short', timeZone: 'UTC' }));
  const diaDeSemana = $derived(
    new Intl.DateTimeFormat(idioma(), { weekday: 'long', timeZone: 'UTC' })
  );

  let datos = $state.raw<ReadingYear | null>(null);
  let fallo = $state(false);
  let creando = $state(false);
  // Cada visita, otra frase; con «Otra frase», la siguiente.
  let semilla = Math.floor(Math.random() * 1000);
  let raiz: HTMLElement | undefined = $state();

  const todas = $derived(datos ? casillas(datos.year, datos.days) : []);
  const columnas = $derived((todas.at(-1)?.semana ?? 52) + 1);

  async function cargar(anio: number | null) {
    fallo = false;
    try {
      datos = await readingYear(anio, semilla);
    } catch {
      fallo = true;
    }
  }

  onMount(() => {
    void cargar(inicial);
    raiz?.querySelector<HTMLElement>('button')?.focus();
  });

  function poner(plantilla: string, valores: Record<string, string>): string {
    return plantilla.replace(/\{(\w+)\}/g, (todo, clave: string) => valores[clave] ?? todo);
  }

  const portada = (libro: YearBook, ancho: number) =>
    libro.hasCover
      ? urlPortada('libro', libro.editionId, ancho, versionDePortada(libro.editionId))
      : null;

  /** Lo que se destaca, y solo lo que hay: una casilla a cero no dice nada. */
  const detalles = $derived.by(() => {
    if (!datos) return [];
    const lista: { nombre: string; valor: string; nota?: string }[] = [];
    if (datos.bestDay) {
      lista.push({
        nombre: t.mejorDia,
        valor: diaLargo.format(comoFecha(datos.bestDay.date)),
        nota: duracion(datos.bestDay.minutes)
      });
    }
    if (datos.bestHour !== null) {
      lista.push({
        nombre: t.mejorHora,
        valor: poner(t.mejorHoraValor, { hora: `${String(datos.bestHour).padStart(2, '0')}:00` })
      });
    }
    if (datos.bestWeekday !== null) {
      // El 2024-01-01 fue lunes.
      const dia = new Date(Date.UTC(2024, 0, 1 + datos.bestWeekday));
      lista.push({ nombre: t.mejorSemana, valor: diaDeSemana.format(dia) });
    }
    for (const [nombre, cuantos] of [
      [t.pasajes, datos.highlights],
      [t.notas, datos.notes],
      [t.palabras, datos.words],
      [t.escuchados, datos.listened]
    ] as const) {
      if (cuantos > 0) lista.push({ nombre, valor: cifra.format(cuantos) });
    }
    return lista;
  });

  /** La cifra grande: los terminados, o el tiempo si no se terminó ninguno. */
  const principal = $derived.by(() => {
    if (!datos) return { cifra: '', detalle: '' };
    if (datos.finished === 0) return { cifra: duracion(datos.totalMinutes), detalle: t.leyendo };
    return {
      cifra: cifra.format(datos.finished),
      detalle: datos.finished === 1 ? t.terminasteUno : t.terminaste
    };
  });

  const resumen = $derived.by(() => {
    if (!datos) return [];
    return [
      ...(datos.finished > 0 ? [`${duracion(datos.totalMinutes)} ${t.leyendo}`] : []),
      datos.activeDays === 1 ? t.unDia : poner(t.dias, { n: cifra.format(datos.activeDays) }),
      datos.books === 1 ? t.unLibro : poner(t.libros, { n: cifra.format(datos.books) })
    ];
  });

  const elPrimero = $derived(datos?.topBooks[0] ?? null);
  const quien = $derived(datos?.topAuthors[0] ?? null);
</script>

<section class="nb-anio" bind:this={raiz} aria-labelledby="nb-anio-titulo">
  <header class="nb-anio-cabecera">
    <IconButton etiqueta={t.volver} onclick={alVolver}><Icon nombre="atras" /></IconButton>
    <h1 id="nb-anio-titulo">{poner(t.titulo, { anio: String(datos?.year ?? inicial ?? '') })}</h1>
    {#if datos && datos.years.length > 1}
      <MenuSelector
        opciones={datos.years.map((y) => ({ valor: y, etiqueta: String(y) }))}
        valor={datos.year}
        ariaLabel={t.elegirAnio}
        alineacion="derecha"
        onchange={(y) => void cargar(y)}
      />
    {/if}
    {#if datos && datos.totalMinutes > 0}
      <Button variante="primario" onclick={() => (creando = true)}>{t.imagen}</Button>
    {/if}
  </header>

  {#if fallo}
    <p role="alert">{t.noCarga}</p>
    <div><Button onclick={() => void cargar(datos?.year ?? inicial)}>{t.reintentar}</Button></div>
  {:else if !datos}
    <Spinner etiqueta={t.cargando} />
  {:else if datos.books === 0}
    <p class="nb-anio-tenue">{poner(t.sinLectura, { anio: String(datos.year) })}</p>
  {:else}
    <div class="nb-anio-hero">
      <div>
        <p class="nb-anio-principal">
          <strong>{principal.cifra}</strong>
          <span>{principal.detalle}</span>
        </p>
        <ul class="nb-anio-resumen">
          {#each resumen as dato (dato)}<li>{dato}</li>{/each}
        </ul>
      </div>
      {#if datos.finishedBooks.length > 0}
        <div class="nb-anio-abanico" aria-hidden="true">
          {#each datos.finishedBooks.slice(-3) as libro (libro.editionId)}
            <span
              ><Cover
                titulo={libro.title}
                autor={null}
                imagen={portada(libro, 200)}
                ancho={104}
              /></span
            >
          {/each}
        </div>
      {/if}
    </div>

    <section class="nb-anio-tarjeta" aria-labelledby="nb-anio-dias">
      <h2 id="nb-anio-dias">{t.calendario}</h2>
      <div class="nb-anio-calendario" style:--semanas={columnas}>
        <div class="nb-anio-meses" aria-hidden="true">
          {#each meses(todas) as { mes, semana } (mes)}
            <span style:grid-column-start={semana + 1}
              >{mesCorto.format(new Date(Date.UTC(datos.year, mes, 1)))}</span
            >
          {/each}
        </div>
        <ol aria-label={t.calendario}>
          {#each todas as casilla (casilla.fecha)}
            {@const etiqueta =
              casilla.minutos > 0
                ? poner(t.diaCon, {
                    dia: diaLargo.format(comoFecha(casilla.fecha)),
                    tiempo: duracion(casilla.minutos)
                  })
                : undefined}
            <li
              data-nivel={casilla.nivel}
              style:grid-area="{casilla.dia + 1} / {casilla.semana + 1}"
              title={etiqueta}
              aria-label={etiqueta}
              aria-hidden={casilla.minutos === 0}
            ></li>
          {/each}
        </ol>
      </div>
      <p class="nb-anio-leyenda" aria-hidden="true">
        {t.menos}
        {#each [0, 1, 2, 3, 4] as nivel (nivel)}<span data-nivel={nivel}></span>{/each}
        {t.mas}
      </p>
    </section>

    {#if detalles.length > 0}
      <dl class="nb-anio-detalles">
        {#each detalles as detalle (detalle.nombre)}
          <div>
            <dt>{detalle.nombre}</dt>
            <dd>
              {detalle.valor}{#if detalle.nota}<small>{detalle.nota}</small>{/if}
            </dd>
          </div>
        {/each}
      </dl>
    {/if}

    <div class="nb-anio-pareja">
      {#if elPrimero}
        <section class="nb-anio-tarjeta nb-anio-destacado">
          <Cover
            titulo={elPrimero.title}
            autor={null}
            imagen={portada(elPrimero, 200)}
            ancho={84}
          />
          <div>
            <h2>{t.masTiempoLibro}</h2>
            <p class="nb-anio-nombre">{elPrimero.title}</p>
            {#if elPrimero.authors}<p class="nb-anio-tenue">{elPrimero.authors}</p>{/if}
            <p class="nb-anio-tenue">{duracion(elPrimero.minutes)}</p>
          </div>
        </section>
      {/if}
      {#if quien}
        <section class="nb-anio-tarjeta nb-anio-destacado">
          <span class="nb-anio-retrato" aria-hidden="true"><Icon nombre="autor" tamano={36} /></span
          >
          <div>
            <h2>{t.masTiempoAutor}</h2>
            <p class="nb-anio-nombre">
              {#if alAbrirAutor}
                <button type="button" onclick={() => alAbrirAutor?.(quien.name)}
                  >{quien.name}</button
                >
              {:else}{quien.name}{/if}
            </p>
            <p class="nb-anio-tenue">{duracion(quien.minutes)}</p>
          </div>
        </section>
      {/if}
    </div>

    {#if datos.finishedBooks.length > 0}
      <section class="nb-anio-tarjeta" aria-labelledby="nb-anio-terminados">
        <h2 id="nb-anio-terminados">{t.terminados}</h2>
        <ul class="nb-anio-estante">
          {#each datos.finishedBooks as libro (libro.editionId)}
            <li>
              <Cover titulo={libro.title} autor={null} imagen={portada(libro, 200)} fluida />
              <span class="nb-anio-libro" title={libro.title}>{libro.title}</span>
              {#if libro.finishedOn}
                <span class="nb-anio-tenue">{diaLargo.format(comoFecha(libro.finishedOn))}</span>
              {/if}
            </li>
          {/each}
        </ul>
        {#if datos.finished > datos.finishedBooks.length}
          <p class="nb-anio-tenue">
            {poner(t.terminadosTope, {
              n: cifra.format(datos.finishedBooks.length),
              total: cifra.format(datos.finished)
            })}
          </p>
        {/if}
      </section>
    {/if}

    {#if datos.quote}
      <section class="nb-anio-tarjeta" aria-labelledby="nb-anio-frase">
        <h2 id="nb-anio-frase">{t.frase}</h2>
        <blockquote>{datos.quote.text}</blockquote>
        <div class="nb-anio-pie">
          <p class="nb-anio-tenue">
            {[datos.quote.title, datos.quote.authors].filter(Boolean).join(' · ')}
          </p>
          {#if datos.highlights > 1}
            <Button
              variante="contorno"
              onclick={() => {
                semilla += 1;
                void cargar(datos?.year ?? null);
              }}>{t.otraFrase}</Button
            >
          {/if}
        </div>
      </section>
    {/if}
  {/if}
</section>

{#if creando && datos}
  <CrearImagen
    {datos}
    casillas={todas}
    cifra={principal}
    datosDelPie={[
      ...(datos.finished > 0
        ? [{ valor: duracion(datos.totalMinutes), nombre: t.leyendo }]
        : [
            {
              valor: cifra.format(datos.books),
              nombre: datos.books === 1 ? t.nombreLibro : t.nombreLibros
            }
          ]),
      {
        valor: cifra.format(datos.activeDays),
        nombre: datos.activeDays === 1 ? t.nombreDia : t.nombreDias
      }
    ]}
    alCerrar={() => (creando = false)}
  />
{/if}

<style>
  .nb-anio {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
    padding: var(--nb-space-3) var(--nb-space-5) var(--nb-space-6);
  }

  .nb-anio h1,
  .nb-anio h2,
  .nb-anio p,
  .nb-anio dl,
  .nb-anio dd,
  .nb-anio blockquote {
    margin: 0;
  }

  .nb-anio-cabecera {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-3);
  }

  .nb-anio h1 {
    flex: 1;
    min-width: 12rem;
    font-size: var(--nb-text-xl);
    font-family: var(--nb-font-display);
  }

  .nb-anio h2 {
    font-size: var(--nb-text-md);
    font-weight: 600;
  }

  .nb-anio-tenue {
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-anio-hero {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-7);
    padding: var(--nb-space-6);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  .nb-anio-principal {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--nb-space-3);
  }

  .nb-anio-principal strong {
    font-family: var(--nb-font-display);
    font-size: var(--nb-text-display);
    line-height: 1.1;
  }

  .nb-anio-principal span {
    font-size: var(--nb-text-lg);
  }

  .nb-anio-resumen {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-1) var(--nb-space-5);
    margin: var(--nb-space-3) 0 0;
    padding: 0;
    list-style: none;
    font-size: var(--nb-text-md);
  }

  .nb-anio-abanico {
    display: flex;
    flex: 0 0 auto;
    padding-inline-end: var(--nb-space-4);
  }

  .nb-anio-abanico > span {
    margin-inline-start: calc(-1 * var(--nb-space-6));
    border-radius: var(--nb-radius-sm);
    box-shadow: var(--nb-sombra-tarjeta);
    transform: rotate(-6deg);
  }

  .nb-anio-abanico > span:nth-child(2) {
    transform: rotate(0deg);
  }

  .nb-anio-abanico > span:nth-child(3) {
    transform: rotate(6deg);
  }

  .nb-anio-tarjeta {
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

  .nb-anio-calendario {
    --hueco: 3px;

    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
  }

  .nb-anio-meses,
  .nb-anio-calendario ol {
    display: grid;
    grid-template-columns: repeat(var(--semanas), minmax(0, 1fr));
    gap: var(--hueco);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-anio-meses span {
    grid-row: 1;
    grid-column-end: span 4;
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
    white-space: nowrap;
  }

  .nb-anio-calendario li {
    aspect-ratio: 1;
  }

  .nb-anio [data-nivel] {
    border-radius: 2px;
    background: color-mix(in srgb, var(--m3c-on-surface) 9%, transparent);
  }

  .nb-anio [data-nivel='1'] {
    background: color-mix(in srgb, var(--m3c-primary) 32%, transparent);
  }

  .nb-anio [data-nivel='2'] {
    background: color-mix(in srgb, var(--m3c-primary) 54%, transparent);
  }

  .nb-anio [data-nivel='3'] {
    background: color-mix(in srgb, var(--m3c-primary) 77%, transparent);
  }

  .nb-anio [data-nivel='4'] {
    background: var(--m3c-primary);
  }

  .nb-anio .nb-anio-leyenda {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--nb-space-1);
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-anio-leyenda span {
    width: 11px;
    height: 11px;
  }

  .nb-anio-detalles {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-3);
  }

  .nb-anio-detalles > div {
    flex: 1 1 13rem;
    padding: var(--nb-space-4);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container);
  }

  .nb-anio-detalles dt {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-anio-detalles dd {
    margin-block-start: var(--nb-space-1);
    font-size: var(--nb-text-lg);
    font-weight: 600;
  }

  .nb-anio-detalles small {
    display: block;
    font-size: var(--nb-text-xs);
    font-weight: 400;
    color: var(--m3c-on-surface-variant);
  }

  .nb-anio-pareja {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(20rem, 1fr));
    gap: var(--nb-space-4);
  }

  .nb-anio-destacado {
    flex-direction: row;
    align-items: center;
  }

  .nb-anio-destacado > div {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    min-width: 0;
  }

  .nb-anio-destacado h2 {
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-anio-nombre,
  .nb-anio-nombre button {
    font-family: var(--nb-font-display);
    font-size: var(--nb-text-lg);
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .nb-anio-nombre button {
    padding: 0;
    border: none;
    background: transparent;
    color: inherit;
    text-align: start;
    cursor: pointer;
  }

  .nb-anio-nombre button:hover {
    color: var(--m3c-primary);
  }

  .nb-anio-retrato {
    display: grid;
    flex: 0 0 auto;
    place-items: center;
    width: 5.25rem;
    height: 5.25rem;
    border-radius: 50%;
    background: var(--m3c-tertiary-container);
    color: var(--m3c-on-tertiary-container);
  }

  .nb-anio-estante {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(7rem, 1fr));
    gap: var(--nb-space-4);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-anio-estante li {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    min-width: 0;
  }

  .nb-anio-libro {
    overflow: hidden;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nb-anio blockquote {
    max-width: 60ch;
    padding-inline-start: var(--nb-space-4);
    border-inline-start: 3px solid var(--m3c-primary);
    font-family: var(--nb-font-display);
    font-size: var(--nb-text-lg);
    line-height: 1.6;
  }

  .nb-anio-pie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-3);
  }

  :global([data-ancho='compacto']) .nb-anio-abanico {
    display: none;
  }
</style>
