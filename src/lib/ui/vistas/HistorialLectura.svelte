<!--
  @component
  El historial de «Tu lectura»: el último mes día a día, a qué horas y qué días
  de la semana se lee, y los libros y autores con más tiempo. Todo sale de las
  sesiones que ya se guardaban (`reading_history`), sin red y sin IA.

  Las gráficas son barras de la propia hoja, con los colores del tema: no hace
  falta una biblioteca de gráficas para enseñar treinta barras, y así se ven
  igual en todos los temas.
-->
<script lang="ts">
  import { urlPortada } from '$core/ipc';
  import { versionDePortada } from '$core/portadas.svelte';
  import { porcentajeLeido } from '$core/progreso';
  import type { HistorialDeLectura } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import Icon from '../Icon.svelte';
  import Cover from './Cover.svelte';

  let {
    historial,
    t,
    alAbrirAutor
  }: {
    historial: HistorialDeLectura;
    t: Readonly<Record<string, string>>;
    alAbrirAutor?: (nombre: string) => void;
  } = $props();

  const numeros = $derived(new Intl.NumberFormat(idioma()));
  const fechaCorta = $derived(
    new Intl.DateTimeFormat(idioma(), { day: 'numeric', month: 'short', timeZone: 'UTC' })
  );
  const diaLargo = $derived(
    new Intl.DateTimeFormat(idioma(), {
      weekday: 'long',
      day: 'numeric',
      month: 'long',
      timeZone: 'UTC'
    })
  );
  // Lunes primero, como lo devuelve el runtime. El 2024-01-01 fue lunes.
  const diasSemana = $derived(
    Array.from({ length: 7 }, (_, i) =>
      new Intl.DateTimeFormat(idioma(), { weekday: 'short', timeZone: 'UTC' }).format(
        new Date(Date.UTC(2024, 0, 1 + i))
      )
    )
  );

  /** `AAAA-MM-DD` como fecha UTC, para formatearla sin que la zona la mueva un día. */
  const comoFecha = (iso: string) => new Date(`${iso}T00:00:00Z`);

  function duracion(minutos: number): string {
    if (minutos < 60) return (t.minutosCortos ?? '{m}').replace('{m}', numeros.format(minutos));
    const h = Math.floor(minutos / 60);
    const m = minutos % 60;
    return (m === 0 ? (t.horasCortas ?? '{h}') : (t.horasYMinutos ?? '{h} {m}'))
      .replace('{h}', numeros.format(h))
      .replace('{m}', numeros.format(m));
  }

  const maximoDia = $derived(Math.max(1, ...historial.days.map((d) => d.minutes)));
  const minutosDelMes = $derived(historial.days.reduce((s, d) => s + d.minutes, 0));
  const diasConLectura = $derived(historial.days.filter((d) => d.minutes > 0).length);
  const maximoHora = $derived(Math.max(1, ...historial.byHour));
  const maximoSemana = $derived(Math.max(1, ...historial.byWeekday));
  const horaFuerte = $derived(
    historial.totalMinutes > 0 ? historial.byHour.indexOf(Math.max(...historial.byHour)) : -1
  );
  const maximoLibro = $derived(Math.max(1, ...historial.topBooks.map((l) => l.minutes)));
  const maximoAutor = $derived(Math.max(1, ...historial.topAuthors.map((a) => a.minutes)));

  const pct = (valor: number, maximo: number) => `${Math.round((valor / maximo) * 100)}%`;

  function franja(hora: number): string {
    if (hora < 6) return t.franjaMadrugada ?? '';
    if (hora < 12) return t.franjaManana ?? '';
    if (hora < 19) return t.franjaTarde ?? '';
    return t.franjaNoche ?? '';
  }

  function iniciales(nombre: string): string {
    const partes = nombre.trim().split(/\s+/).filter(Boolean);
    if (partes.length === 0) return '?';
    if (partes.length === 1) return (partes[0]?.slice(0, 2) ?? '?').toUpperCase();
    return `${partes[0]?.[0] ?? ''}${partes[partes.length - 1]?.[0] ?? ''}`.toUpperCase();
  }
</script>

<div class="nb-historial">
  <section class="nb-historial-tarjeta" aria-labelledby="historial-mes">
    <header class="nb-historial-cabecera">
      <div>
        <h3 id="historial-mes">{t.ultimoMes}</h3>
        <p>
          {((diasConLectura === 1 ? t.resumenMesUno : t.resumenMes) ?? '')
            .replace('{tiempo}', duracion(minutosDelMes))
            .replace('{dias}', numeros.format(diasConLectura))}
        </p>
      </div>
      {#if diasConLectura > 0}
        <span class="nb-historial-media">
          {(t.mediaPorDia ?? '').replace(
            '{tiempo}',
            duracion(Math.round(minutosDelMes / Math.max(1, diasConLectura)))
          )}
        </span>
      {/if}
    </header>
    <ol class="nb-barras-mes" aria-label={t.ultimoMes}>
      {#each historial.days as dia, i (dia.date)}
        {@const etiqueta = `${diaLargo.format(comoFecha(dia.date))}: ${duracion(dia.minutes)}`}
        <li
          class:nb-barra-hoy={i === historial.days.length - 1}
          title={etiqueta}
          aria-label={etiqueta}
        >
          <span
            class="nb-barra-dia-valor"
            class:nb-barra-vacia={dia.minutes === 0}
            style:height={dia.minutes > 0 ? pct(dia.minutes, maximoDia) : undefined}
          ></span>
        </li>
      {/each}
    </ol>
    <div class="nb-barras-eje" aria-hidden="true">
      <span>{fechaCorta.format(comoFecha(historial.days[0]?.date ?? '1970-01-01'))}</span>
      <span>{t.ejeHoy}</span>
    </div>
  </section>

  <div class="nb-historial-pareja">
    <section class="nb-historial-tarjeta" aria-labelledby="historial-horas">
      <header class="nb-historial-cabecera">
        <div>
          <h3 id="historial-horas">{t.cuandoLees}</h3>
          <p>
            {horaFuerte >= 0
              ? (t.horaFuerte ?? '')
                  .replace('{franja}', franja(horaFuerte))
                  .replace('{hora}', `${String(horaFuerte).padStart(2, '0')}:00`)
              : t.sinDatos}
          </p>
        </div>
      </header>
      <ol class="nb-barras-horas" aria-label={t.cuandoLees}>
        {#each historial.byHour as minutos, hora (hora)}
          {@const etiqueta = `${String(hora).padStart(2, '0')}:00: ${duracion(minutos)}`}
          <li title={etiqueta} aria-label={etiqueta} class:nb-hora-fuerte={hora === horaFuerte}>
            <span
              class="nb-barra-hora-valor"
              class:nb-barra-vacia={minutos === 0}
              style:height={minutos > 0 ? pct(minutos, maximoHora) : undefined}
            ></span>
          </li>
        {/each}
      </ol>
      <div class="nb-barras-eje" aria-hidden="true">
        <span>00</span><span>06</span><span>12</span><span>18</span><span>23</span>
      </div>
    </section>

    <section class="nb-historial-tarjeta" aria-labelledby="historial-semana">
      <header class="nb-historial-cabecera">
        <div>
          <h3 id="historial-semana">{t.porDiaDeSemana}</h3>
          <p>{t.porDiaDeSemanaAyuda}</p>
        </div>
      </header>
      <ul class="nb-semana">
        {#each historial.byWeekday as minutos, dia (dia)}
          <li>
            <span class="nb-semana-dia">{diasSemana[dia]}</span>
            <span class="nb-semana-carril">
              <span class="nb-semana-valor" style:width={pct(minutos, maximoSemana)}></span>
            </span>
            <span class="nb-semana-cifra">{duracion(minutos)}</span>
          </li>
        {/each}
      </ul>
    </section>
  </div>

  <div class="nb-historial-pareja">
    <section class="nb-historial-tarjeta" aria-labelledby="historial-libros">
      <header class="nb-historial-cabecera">
        <div>
          <h3 id="historial-libros">{t.masTiempoLibros}</h3>
        </div>
      </header>
      {#if historial.topBooks.length === 0}
        <p class="nb-historial-vacio">{t.sinDatos}</p>
      {:else}
        <ol class="nb-puestos">
          {#each historial.topBooks as libro, i (libro.editionId)}
            <li class="nb-puesto">
              <span class="nb-puesto-numero">{i + 1}</span>
              <Cover
                titulo={libro.title}
                autor={null}
                imagen={libro.hasCover
                  ? urlPortada('libro', libro.editionId, 96, versionDePortada(libro.editionId))
                  : null}
                ancho={36}
              />
              <span class="nb-puesto-texto">
                <span class="nb-puesto-titulo" title={libro.title}>{libro.title}</span>
                {#if libro.authors}<span class="nb-puesto-sub">{libro.authors}</span>{/if}
                <span class="nb-puesto-carril">
                  <span class="nb-puesto-valor" style:width={pct(libro.minutes, maximoLibro)}
                  ></span>
                </span>
              </span>
              <span class="nb-puesto-cifra">
                {duracion(libro.minutes)}
                {#if libro.progression !== null}
                  <small>{numeros.format(porcentajeLeido(libro.progression) ?? 0)} %</small>
                {/if}
              </span>
            </li>
          {/each}
        </ol>
      {/if}
    </section>

    <section class="nb-historial-tarjeta" aria-labelledby="historial-autores">
      <header class="nb-historial-cabecera">
        <div>
          <h3 id="historial-autores">{t.masTiempoAutores}</h3>
        </div>
      </header>
      {#if historial.topAuthors.length === 0}
        <p class="nb-historial-vacio">{t.sinDatos}</p>
      {:else}
        <ol class="nb-puestos">
          {#each historial.topAuthors as autor, i (autor.name)}
            <li>
              <button
                type="button"
                class="nb-puesto nb-puesto-boton"
                disabled={!alAbrirAutor}
                onclick={() => alAbrirAutor?.(autor.name)}
              >
                <span class="nb-puesto-numero">{i + 1}</span>
                <span class="nb-puesto-inicial" aria-hidden="true">{iniciales(autor.name)}</span>
                <span class="nb-puesto-texto">
                  <span class="nb-puesto-titulo">{autor.name}</span>
                  <span class="nb-puesto-sub">
                    {autor.books === 1
                      ? t.unLibro
                      : (t.variosLibros ?? '').replace('{n}', numeros.format(autor.books))}
                  </span>
                  <span class="nb-puesto-carril">
                    <span class="nb-puesto-valor" style:width={pct(autor.minutes, maximoAutor)}
                    ></span>
                  </span>
                </span>
                <span class="nb-puesto-cifra">{duracion(autor.minutes)}</span>
                {#if alAbrirAutor}<Icon nombre="derecha" tamano={16} />{/if}
              </button>
            </li>
          {/each}
        </ol>
      {/if}
    </section>
  </div>
</div>

<style>
  .nb-historial {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-4);
  }

  .nb-historial-pareja {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--nb-space-4);
  }

  .nb-historial-tarjeta {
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

  .nb-historial-cabecera {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--nb-space-3);
  }

  .nb-historial-cabecera h3 {
    margin: 0;
    font-size: var(--nb-text-md);
    font-weight: 600;
    color: var(--m3c-on-surface);
  }

  .nb-historial-cabecera p,
  .nb-historial-vacio {
    margin: var(--nb-space-1) 0 0;
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-historial-media {
    flex: 0 0 auto;
    padding: var(--nb-space-1) var(--nb-space-3);
    border-radius: var(--nb-radius-full);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-size: var(--nb-text-xs);
    font-weight: 600;
  }

  /* Treinta barras de abajo arriba; la de hoy, con el color principal. */
  .nb-barras-mes,
  .nb-barras-horas {
    display: grid;
    align-items: end;
    gap: var(--nb-space-1);
    height: 9rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-barras-mes {
    grid-template-columns: repeat(30, minmax(0, 1fr));
  }

  .nb-barras-horas {
    grid-template-columns: repeat(24, minmax(0, 1fr));
    height: 6rem;
  }

  .nb-barras-mes li,
  .nb-barras-horas li {
    display: flex;
    align-items: flex-end;
    height: 100%;
  }

  .nb-barra-dia-valor,
  .nb-barra-hora-valor {
    display: block;
    width: 100%;
    min-height: 4px;
    border-radius: var(--nb-radius-xs) var(--nb-radius-xs) 0 0;
    background: color-mix(in srgb, var(--m3c-primary) 55%, transparent);
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-barras-mes li:hover .nb-barra-dia-valor,
  .nb-barras-horas li:hover .nb-barra-hora-valor {
    background: var(--m3c-primary);
  }

  .nb-barra-hoy .nb-barra-dia-valor,
  .nb-hora-fuerte .nb-barra-hora-valor {
    background: var(--m3c-primary);
  }

  .nb-barra-vacia {
    min-height: 2px;
    background: var(--m3c-surface-container-highest);
  }

  .nb-barras-eje {
    display: flex;
    justify-content: space-between;
    margin-top: calc(-1 * var(--nb-space-2));
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
    font-variant-numeric: tabular-nums;
  }

  .nb-semana {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-semana li {
    display: grid;
    grid-template-columns: 3rem minmax(0, 1fr) 4.5rem;
    align-items: center;
    gap: var(--nb-space-3);
    font-size: var(--nb-text-sm);
  }

  .nb-semana-dia {
    color: var(--m3c-on-surface-variant);
    text-transform: capitalize;
  }

  .nb-semana-carril,
  .nb-puesto-carril {
    display: block;
    height: 6px;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }

  .nb-semana-valor,
  .nb-puesto-valor {
    display: block;
    height: 100%;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-tertiary);
  }

  .nb-semana-cifra,
  .nb-puesto-cifra {
    justify-self: end;
    color: var(--m3c-on-surface);
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    font-size: var(--nb-text-sm);
    white-space: nowrap;
  }

  .nb-puestos {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-puesto {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    width: 100%;
    min-width: 0;
    padding: var(--nb-space-2);
    border-radius: var(--nb-radius-md);
  }

  .nb-puesto-boton {
    border: none;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-puesto-boton:hover:not(:disabled) {
    background: var(--m3c-surface-container-high);
  }

  .nb-puesto-boton:focus-visible {
    outline: 2px solid var(--m3c-primary);
    outline-offset: 2px;
  }

  .nb-puesto-boton:disabled {
    cursor: default;
  }

  .nb-puesto-numero {
    flex: 0 0 1.25rem;
    color: var(--m3c-on-surface-variant);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }

  .nb-puesto-inicial {
    display: grid;
    place-items: center;
    flex: 0 0 2.5rem;
    height: 2.5rem;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-tertiary-container);
    color: var(--m3c-on-tertiary-container);
    font-size: var(--nb-text-sm);
    font-weight: 700;
  }

  .nb-puesto-texto {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    flex: 1 1 auto;
    min-width: 0;
  }

  .nb-puesto-titulo {
    font-size: var(--nb-text-sm);
    font-weight: 600;
    color: var(--m3c-on-surface);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-puesto-sub {
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-puesto-cifra {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }

  .nb-puesto-cifra small {
    font-size: var(--nb-text-xs);
    font-weight: 400;
    color: var(--m3c-on-surface-variant);
  }

  :global([data-ancho='compacto']) .nb-historial-pareja,
  :global([data-ancho='medio']) .nb-historial-pareja {
    grid-template-columns: minmax(0, 1fr);
  }
</style>
