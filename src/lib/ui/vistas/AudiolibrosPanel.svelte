<!--
  @component
  Preparador de Audiolibros (estilo NB Sound · CajonKaraoke).

  Solo permite preparar el libro abierto (completo o por selección de capítulos),
  una serie o una colección, en orden y mostrando el avance y tiempo restante (ETA).
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import { onDomainEvent, rutaDeImagen } from '$core/ipc';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_PANELES } from '$lib/i18n/locales/paneles';
  import { TEXTOS_DE_AUDIO } from '$lib/i18n/locales/audio';
  import { mensajeDeError } from '$lib/i18n/errores';
  import type {
    AudioEstimate,
    AudioJob,
    AudioQueued,
    AudioScope,
    CollectionSummary,
    NavigationEntry,
    PreparedAudio,
    Shelf,
    ShelfPage,
    ShelfQuery
  } from '$lib/bindings';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import MenuSelector from '../MenuSelector.svelte';
  import Spinner from '../Spinner.svelte';
  import { tramosPreparables } from '../lector/capitulo';

  interface Props {
    /**
     * El libro que se prepara: el abierto en el lector, con su índice, o el elegido en
     * la Biblioteca, que lo pide aquí.
     */
    libro?: {
      editionId: string;
      title: string;
      navegacion?: readonly NavigationEntry[];
      abierto?: boolean;
    } | null;
    /** Se llegó desde la ficha de un libro: se empieza por él y no por donde se dejó. */
    empezarPorElLibro?: boolean;
    /** Colección activa como selección por defecto si no se elige otra. */
    coleccion?: { id: string; name: string } | null;
    /** Todas las colecciones disponibles para preparar en orden. */
    colecciones?: readonly CollectionSummary[];
    /** Consulta estanterías de series disponibles. */
    cargarSeries?: (query: ShelfQuery) => Promise<ShelfPage>;
    /** La voz elegida, o nada para la de fábrica del modelo. */
    voz?: string | null;
    /** Enseñar en la biblioteca lo que ya está preparado. */
    alVerPreparados?: () => void;
    /** Ponerlo a sonar en Audiolibros. */
    alEscuchar?: (editionId: string) => void;
    etiquetas?: Readonly<Record<string, string>>;
  }

  let {
    libro = null,
    empezarPorElLibro = false,
    coleccion = null,
    colecciones = [],
    cargarSeries,
    voz = null,
    alVerPreparados,
    alEscuchar,
    etiquetas
  }: Props = $props();

  const t = $derived({
    ...TEXTOS_DE_PANELES[idioma()].voz,
    ...TEXTOS_DE_AUDIO[idioma()],
    ...etiquetas
  } as Record<string, string>);
  const texto = (clave: string): string => t[clave] ?? clave;
  const numero = $derived(new Intl.NumberFormat(idioma(), { maximumFractionDigits: 1 }));

  const comandos = () => import('$core/ipc/voz');

  type ModoOrigen = 'libro' | 'serie' | 'coleccion';
  type AlcanceLibro = 'completo' | 'capitulos';

  /*
   * El panel se abre donde se dejó: el tipo elegido (Libro abierto, Serie,
   * Colección) y la serie o colección marcada, entre aperturas y entre sesiones.
   * «Libro» se restaura aunque no haya un libro abierto: la pestaña ya explica que
   * hay que abrir uno. Antes se cambiaba a «Colección» y, como el cambio se
   * guardaba, el panel acababa siempre en Colección.
   */
  const CLAVE_MODO = 'nb-books:audiolibros-modo';
  const CLAVE_SERIE = 'nb-books:audiolibros-serie';
  const CLAVE_COLECCION = 'nb-books:audiolibros-coleccion';
  const MODOS: readonly ModoOrigen[] = ['libro', 'serie', 'coleccion'];
  function leer(clave: string): string | null {
    try {
      return localStorage.getItem(clave);
    } catch {
      return null;
    }
  }
  function recordar(clave: string, valor: string) {
    try {
      if (valor) localStorage.setItem(clave, valor);
    } catch {
      /* sin almacenamiento: se sigue sin recordar */
    }
  }
  function modoGuardado(): ModoOrigen | null {
    const v = leer(CLAVE_MODO) as ModoOrigen | null;
    return v && MODOS.includes(v) ? v : null;
  }
  let modoOrigen = $state<ModoOrigen>(
    untrack(() =>
      empezarPorElLibro ? 'libro' : (modoGuardado() ?? (libro ? 'libro' : 'coleccion'))
    )
  );
  $effect(() => recordar(CLAVE_MODO, modoOrigen));
  let alcanceLibro = $state<AlcanceLibro>('completo');
  let seleccionados = $state<Set<string>>(new Set());

  let seriesDisponibles = $state<Shelf[]>([]);
  let serieElegida = $state<string>(untrack(() => leer(CLAVE_SERIE) ?? ''));
  let coleccionElegida = $state<string>(
    untrack(() => {
      const guardada = leer(CLAVE_COLECCION);
      if (coleccion?.id) return coleccion.id;
      if (guardada && colecciones.some((c) => c.id === guardada)) return guardada;
      return colecciones[0]?.id ?? '';
    })
  );
  $effect(() => recordar(CLAVE_SERIE, serieElegida));
  $effect(() => recordar(CLAVE_COLECCION, coleccionElegida));

  const edicion = $derived(libro?.editionId);
  let indiceLeido = $state.raw<{ de: string; entradas: readonly NavigationEntry[] } | null>(null);
  const capitulos = $derived(
    tramosPreparables(
      libro?.navegacion ?? (indiceLeido?.de === edicion ? (indiceLeido?.entradas ?? []) : [])
    )
  );

  $effect(() => {
    void edicion;
    alcanceLibro = 'completo';
    seleccionados = new Set();
  });

  // Un libro sin abrir no trae su índice. Si no se deja leer, queda preparar el entero.
  $effect(() => {
    if (!edicion || libro?.navegacion) return;
    const de = edicion;
    void comandos()
      .then(({ audioChapters }) => audioChapters(de))
      .then(({ entries }) => {
        if (edicion === de) indiceLeido = { de, entradas: entries };
      })
      .catch(() => undefined);
  });

  $effect(() => {
    if (coleccion?.id) coleccionElegida = coleccion.id;
    else if (!coleccionElegida && colecciones[0]) coleccionElegida = colecciones[0].id;
  });

  $effect(() => {
    if (modoOrigen !== 'serie' || !cargarSeries || seriesDisponibles.length > 0) return;
    void cargarSeries({ kind: 'series', search: '', limit: 120 })
      .then((res) => {
        seriesDisponibles = res.shelves;
        // La serie recordada puede ya no existir (se vació o se renombró).
        if (!res.shelves.some((s) => s.key === serieElegida)) {
          serieElegida = res.shelves[0]?.key ?? '';
        }
      })
      .catch(() => undefined);
  });

  const alcance = $derived<AudioScope | null>(
    libro ? { kind: 'book', editionId: libro.editionId, title: libro.title } : null
  );

  let coste = $state<AudioEstimate | null>(null);
  let preparado = $state<PreparedAudio | null>(null);
  let trabajo = $state<AudioJob | null>(null);
  let cola = $state<AudioQueued[]>([]);
  let muestra = $state<string | null>(null);
  let fallo = $state<string | null>(null);
  let aviso = $state<string | null>(null);
  let pidiendo = $state(false);
  let confirmandoCancelar = $state(false);
  let cancelando = $state(false);
  /** Parar espera a que acabe la frase en curso: hasta entonces no se admite otro. */
  const parando = $derived(cancelando && trabajo !== null);
  const ocupado = $derived(pidiendo || parando);

  /** Cancelar no deja nada: con algo ya hecho, se pregunta antes. */
  async function cancelar() {
    if ((trabajo?.done ?? 0) > 0 && !confirmandoCancelar) {
      confirmandoCancelar = true;
      return;
    }
    confirmandoCancelar = false;
    cancelando = true;
    try {
      const { cancelAudio } = await comandos();
      await cancelAudio();
      await mirar();
      if (!trabajo) cancelando = false;
    } catch (e) {
      cancelando = false;
      fallo = mensajeDeError(e);
    }
  }

  async function mirar() {
    try {
      fallo = null;
      const { audioJob, audioQueue, estimateAudio, preparedAudio } = await comandos();
      [trabajo, cola] = await Promise.all([audioJob(), audioQueue()]);
      coste = alcance ? await estimateAudio(alcance, voz) : null;
      preparado = alcance ? await preparedAudio(alcance, voz) : null;
    } catch (e) {
      fallo = mensajeDeError(e);
    }
  }

  $effect(() => {
    void alcance;
    void mirar();
  });

  $effect(() => {
    const suscripciones = [
      onDomainEvent('AudioJobProgress', (evento) => {
        trabajo = {
          editionId: evento.editionId,
          title: trabajo?.title ?? libro?.title ?? '',
          done: evento.done,
          total: evento.total,
          remainingMs: evento.remainingMs,
          queued: evento.queued
        };
      }),
      onDomainEvent('AudioJobFinished', (evento) => {
        trabajo = null;
        confirmandoCancelar = false;
        cancelando = false;
        aviso =
          evento.outcome === 'done'
            ? texto('audiolibrosTerminado')
            : evento.outcome === 'cancelled'
              ? texto('prepararCancelado')
              : `${texto('prepararSeDetuvo')} ${mensajeDeError({ code: evento.reasonCode })}`;
        void mirar();
      })
    ];
    return () => {
      for (const suscripcion of suscripciones) void suscripcion.then((quitar) => quitar());
    };
  });

  async function prepararLibroCompleto() {
    if (!alcance) return;
    pidiendo = true;
    fallo = null;
    aviso = null;
    try {
      const { audioJob, audioQueue, startAudio } = await comandos();
      await startAudio(alcance, voz);
      [trabajo, cola] = await Promise.all([audioJob(), audioQueue()]);
    } catch (e) {
      fallo = mensajeDeError(e);
    } finally {
      pidiendo = false;
    }
  }

  async function prepararCapitulosSeleccionados() {
    if (!libro || seleccionados.size === 0) return;
    pidiendo = true;
    fallo = null;
    aviso = null;
    try {
      const { audioJob, audioQueue, startAudio } = await comandos();
      const elegidos = capitulos.filter((c) => seleccionados.has(c.clave));
      for (const cap of elegidos) {
        await startAudio(
          {
            kind: 'chapter',
            editionId: libro.editionId,
            hrefs: cap.hrefs,
            fromPosition: cap.desde,
            toPosition: cap.hasta,
            title: cap.titulo || libro.title
          },
          voz
        );
      }
      aviso = `${elegidos.length} ${texto('audiolibrosEncoladas')}`;
      [trabajo, cola] = await Promise.all([audioJob(), audioQueue()]);
    } catch (e) {
      fallo = mensajeDeError(e);
    } finally {
      pidiendo = false;
    }
  }

  async function encolarSerie() {
    if (!serieElegida) return;
    pidiendo = true;
    fallo = null;
    aviso = null;
    try {
      const { audioJob, audioQueue, startAudioSeries } = await comandos();
      const cuantas = await startAudioSeries(serieElegida, voz);
      aviso = `${cuantas} ${texto('audiolibrosEncoladas')}`;
      [trabajo, cola] = await Promise.all([audioJob(), audioQueue()]);
    } catch (e) {
      fallo = mensajeDeError(e);
    } finally {
      pidiendo = false;
    }
  }

  async function encolarColeccion() {
    if (!coleccionElegida) return;
    pidiendo = true;
    fallo = null;
    aviso = null;
    try {
      const { audioJob, audioQueue, startAudioCollection } = await comandos();
      const cuantas = await startAudioCollection(coleccionElegida, voz);
      aviso = `${cuantas} ${texto('audiolibrosEncoladas')}`;
      [trabajo, cola] = await Promise.all([audioJob(), audioQueue()]);
    } catch (e) {
      fallo = mensajeDeError(e);
    } finally {
      pidiendo = false;
    }
  }

  async function escucharMuestra() {
    if (!alcance) return;
    pidiendo = true;
    try {
      const { sampleAudio } = await comandos();
      const ruta = await sampleAudio(alcance, voz);
      const respuesta = await fetch(rutaDeImagen(ruta));
      const blob = await respuesta.blob();
      if (muestra) URL.revokeObjectURL(muestra);
      muestra = URL.createObjectURL(blob);
    } catch (e) {
      fallo = mensajeDeError(e);
    } finally {
      pidiendo = false;
    }
  }

  function alternarCapitulo(clave: string) {
    const next = new Set(seleccionados);
    if (next.has(clave)) next.delete(clave);
    else next.add(clave);
    seleccionados = next;
  }

  function duracion(segundos: number): string {
    const minutos = Math.floor(segundos / 60);
    if (minutos < 1) return `${Math.max(1, Math.round(segundos))} s`;
    if (minutos < 60) return `${minutos} min`;
    return `${numero.format(minutos / 60)} h`;
  }

  const megas = (bytes: number) => `${numero.format(bytes / 1024 ** 2)} MB`;
  const porcentajeTrabajo = $derived(
    trabajo ? Math.min(100, Math.round((trabajo.done / Math.max(trabajo.total, 1)) * 100)) : 0
  );
</script>

<section class="nb-karaoke">
  {#if trabajo}
    <div class="nb-tarjeta nb-progreso-activo" role="status" aria-live="polite">
      <div class="nb-progreso-cabecera">
        <span class="nb-rotulo">{texto('audiolibrosTitulo')}</span>
        <span class="nb-pct">{porcentajeTrabajo}%</span>
      </div>
      <strong class="nb-progreso-titulo">{trabajo.title || texto('audiolibrosTitulo')}</strong>
      <div
        class="nb-barra-riel"
        role="progressbar"
        aria-valuemin="0"
        aria-valuemax={trabajo.total}
        aria-valuenow={trabajo.done}
        aria-label={texto('audiolibrosTitulo')}
      >
        <div class="nb-barra-fill" style:width="{porcentajeTrabajo}%"></div>
      </div>
      <div class="nb-progreso-meta">
        <span>{trabajo.done} {texto('prepararDe')} {trabajo.total}</span>
        {#if trabajo.remainingMs !== null}
          <span>{texto('prepararFalta')} {duracion(trabajo.remainingMs / 1000)}</span>
        {/if}
      </div>
      {#if confirmandoCancelar}
        <p class="nb-ayuda" role="alert">
          {texto('prepararSePierde').replace('{n}', String(porcentajeTrabajo))}
        </p>
      {/if}
      <div class="nb-acciones-fila">
        {#if confirmandoCancelar}
          <Button variante="primario" onclick={() => (confirmandoCancelar = false)}>
            {texto('prepararSeguir')}
          </Button>
        {/if}
        <Button variante="secundario" deshabilitado={parando} onclick={() => void cancelar()}>
          {parando
            ? texto('prepararCancelando')
            : confirmandoCancelar
              ? texto('prepararDescartar')
              : texto('prepararCancelar')}
        </Button>
      </div>
    </div>
  {/if}

  {#if fallo}
    <p class="nb-fallo" role="alert">{fallo}</p>
  {/if}
  {#if aviso}
    <p class="nb-aviso-estado" role="status">{aviso}</p>
  {/if}

  <div class="nb-segmentado" role="tablist" aria-label={texto('audiolibrosTitulo')}>
    <button
      type="button"
      role="tab"
      class="nb-segmento"
      aria-selected={modoOrigen === 'libro'}
      onclick={() => (modoOrigen = 'libro')}
    >
      <Icon nombre="lector" tamano={15} />
      {libro && libro.abierto === false
        ? texto('audiolibrosLibroElegido')
        : texto('audiolibrosModoLibro')}
    </button>
    <button
      type="button"
      role="tab"
      class="nb-segmento"
      aria-selected={modoOrigen === 'serie'}
      onclick={() => (modoOrigen = 'serie')}
    >
      <Icon nombre="serie" tamano={15} />
      {texto('audiolibrosModoSerie')}
    </button>
    <button
      type="button"
      role="tab"
      class="nb-segmento"
      aria-selected={modoOrigen === 'coleccion'}
      onclick={() => (modoOrigen = 'coleccion')}
    >
      <Icon nombre="carpeta" tamano={15} />
      {texto('audiolibrosModoColeccion')}
    </button>
  </div>

  {#if modoOrigen === 'libro'}
    {#if !libro}
      <p class="nb-ayuda">{texto('audiolibrosElige')}</p>
    {:else}
      <div class="nb-tarjeta">
        <p class="nb-libro-titulo">{libro.title}</p>

        {#if capitulos.length > 0}
          <div class="nb-alcance-tabs">
            <button
              type="button"
              class="nb-ficha-opcion"
              aria-pressed={alcanceLibro === 'completo'}
              onclick={() => (alcanceLibro = 'completo')}
            >
              {texto('audiolibrosAlcanceLibro')}
            </button>
            <button
              type="button"
              class="nb-ficha-opcion"
              aria-pressed={alcanceLibro === 'capitulos'}
              onclick={() => (alcanceLibro = 'capitulos')}
            >
              {texto('audiolibrosAlcanceCapitulos')}
            </button>
          </div>
        {/if}

        {#if alcanceLibro === 'capitulos' && capitulos.length > 0}
          <div class="nb-capitulos-cab">
            <span class="nb-rotulo">{texto('audiolibrosCapitulosElegir')}</span>
            <div class="nb-capitulos-rapido">
              <button
                type="button"
                class="nb-enlace-mini"
                onclick={() => (seleccionados = new Set(capitulos.map((c) => c.clave)))}
              >
                {texto('audiolibrosTodosCapitulos')}
              </button>
              <button
                type="button"
                class="nb-enlace-mini"
                onclick={() => (seleccionados = new Set())}
              >
                {texto('audiolibrosNingunCapitulo')}
              </button>
            </div>
          </div>
          <ul class="nb-capitulos-lista">
            {#each capitulos as tramo (tramo.clave)}
              <li>
                <label class="nb-cap-fila">
                  <input
                    type="checkbox"
                    checked={seleccionados.has(tramo.clave)}
                    onchange={() => alternarCapitulo(tramo.clave)}
                  />
                  <span>{tramo.titulo || tramo.hrefs[0]}</span>
                </label>
              </li>
            {/each}
          </ul>
          <div class="nb-acciones-fila">
            <Button
              variante="primario"
              deshabilitado={ocupado || seleccionados.size === 0}
              onclick={() => void prepararCapitulosSeleccionados()}
            >
              {texto('audiolibrosPrepararCapitulos').replace('{n}', String(seleccionados.size))}
            </Button>
          </div>
        {:else if preparado}
          <p class="nb-ayuda" role="status">
            {preparado.status === 'partial'
              ? texto('prepararLibroAMedias')
              : texto('prepararLibroListo')}.
          </p>
          <p class="nb-ayuda" role="status">
            {#if preparado.voiceName}{texto('preparadoConVoz').replace(
                '{voz}',
                preparado.voiceName
              )}.{/if}
            {#if !preparado.matchesCurrent}{texto('preparadoVozDiferente')}{/if}
          </p>
          <div class="nb-acciones-fila">
            {#if alEscuchar && libro}
              {@const { editionId } = libro}
              <Button variante="primario" onclick={() => alEscuchar(editionId)}>
                {texto('audiolibrosEscuchar')}
              </Button>
            {/if}
            {#if !preparado.matchesCurrent || preparado.status === 'partial'}
              <Button
                variante="secundario"
                onclick={() => void prepararLibroCompleto()}
                deshabilitado={ocupado}
              >
                {preparado.matchesCurrent ? texto('prepararEntero') : texto('prepararRegenerar')}
              </Button>
            {/if}
            <Button
              variante="secundario"
              onclick={() =>
                void comandos()
                  .then(({ forgetAudio }) => (alcance ? forgetAudio(alcance) : undefined))
                  .then(mirar)}
            >
              {texto('prepararQuitarLibro')}
            </Button>
          </div>
        {:else if coste}
          <p class="nb-ayuda">{texto('audiolibrosAyuda')}</p>
          <dl class="nb-coste">
            <div>
              <dt>{texto('prepararDurara')}</dt>
              <dd>{duracion(coste.audioSeconds)}</dd>
            </div>
            <div>
              <dt>{texto('prepararOcupara')}</dt>
              <dd>{megas(coste.bytes)}</dd>
            </div>
            <div>
              <dt>{texto('prepararTardara')}</dt>
              <dd>
                {coste.workSeconds === null
                  ? texto('prepararSinMedir')
                  : duracion(coste.workSeconds)}
              </dd>
            </div>
            {#if coste.freeBytes !== null}
              <div>
                <dt>{texto('audiolibrosQueda')}</dt>
                <dd>{megas(coste.freeBytes)}</dd>
              </div>
            {/if}
          </dl>

          {#if !coste.fits}
            <p class="nb-fallo" role="alert">{texto('audiolibrosNoCabe')}</p>
          {/if}

          {#if muestra}
            <!-- svelte-ignore a11y_media_has_caption -->
            <audio controls src={muestra}></audio>
          {/if}

          <div class="nb-acciones-fila">
            <Button
              variante="secundario"
              onclick={() => void escucharMuestra()}
              deshabilitado={ocupado}
            >
              {texto('prepararMuestra')}
            </Button>
            <Button
              variante="primario"
              onclick={() => void prepararLibroCompleto()}
              deshabilitado={ocupado || !coste.fits}
            >
              {texto('prepararEmpezar')}
            </Button>
            {#if pidiendo}<Spinner etiqueta={texto('audiolibrosTitulo')} />{/if}
          </div>
        {:else}
          <Spinner etiqueta={texto('audiolibrosTitulo')} />
        {/if}
      </div>
    {/if}
  {:else if modoOrigen === 'serie'}
    <div class="nb-tarjeta">
      {#if seriesDisponibles.length === 0}
        <p class="nb-ayuda">{texto('audiolibrosSinSeries')}</p>
      {:else}
        <div class="nb-campo-grupo">
          <span class="nb-rotulo">{texto('audiolibrosElegirSerie')}</span>
          <MenuSelector
            ariaLabel={texto('audiolibrosElegirSerie')}
            anchoCompleto
            valor={serieElegida}
            opciones={seriesDisponibles.map((s) => ({
              valor: s.key,
              etiqueta: `${s.label} (${s.count})`
            }))}
            onchange={(v) => (serieElegida = String(v))}
          />
        </div>
        <div class="nb-acciones-fila">
          <Button
            variante="primario"
            deshabilitado={ocupado || !serieElegida}
            onclick={() => void encolarSerie()}
          >
            {texto('audiolibrosSerie')}
          </Button>
        </div>
      {/if}
    </div>
  {:else}
    <div class="nb-tarjeta">
      {#if colecciones.length === 0}
        <p class="nb-ayuda">{texto('audiolibrosSinColecciones')}</p>
      {:else}
        <div class="nb-campo-grupo">
          <span class="nb-rotulo">{texto('audiolibrosElegirColeccion')}</span>
          <MenuSelector
            ariaLabel={texto('audiolibrosElegirColeccion')}
            anchoCompleto
            valor={coleccionElegida}
            opciones={colecciones.map((col) => ({
              valor: col.id,
              etiqueta: `${col.name} (${col.members})`
            }))}
            onchange={(v) => (coleccionElegida = String(v))}
          />
        </div>
        <div class="nb-acciones-fila">
          <Button
            variante="primario"
            deshabilitado={ocupado || !coleccionElegida}
            onclick={() => void encolarColeccion()}
          >
            {texto('audiolibrosColeccion')}
          </Button>
        </div>
      {/if}
    </div>
  {/if}

  {#if cola.length > 0}
    <div class="nb-tarjeta">
      <span class="nb-rotulo">{texto('audiolibrosEnCola')} ({cola.length})</span>
      <ul class="nb-cola">
        <!-- Sin clave: puede haber varios capítulos del mismo libro. -->
        {#each cola as espera}
          <li>{espera.title}</li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if alVerPreparados}
    <div class="nb-acciones-fila">
      <Button variante="secundario" onclick={alVerPreparados}>
        {texto('audiolibrosVerPreparados')}
      </Button>
    </div>
  {/if}
</section>

<style>
  .nb-karaoke {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
  }

  .nb-tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
    padding: var(--nb-space-4);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }

  .nb-progreso-activo {
    background: color-mix(
      in srgb,
      var(--m3c-secondary-container) 55%,
      var(--m3c-surface-container-high)
    );
  }

  .nb-progreso-cabecera,
  .nb-progreso-meta {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--nb-space-2);
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-pct {
    font-weight: 700;
    color: var(--m3c-primary);
    font-variant-numeric: tabular-nums;
  }

  .nb-progreso-titulo,
  .nb-libro-titulo {
    margin: 0;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    color: var(--m3c-on-surface);
  }

  .nb-barra-riel {
    height: 6px;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }

  .nb-barra-fill {
    height: 100%;
    border-radius: inherit;
    background: var(--m3c-primary);
    transition: width var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-rotulo {
    font-size: var(--nb-text-xs);
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--m3c-on-surface-variant);
  }

  .nb-segmentado {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
    padding: var(--nb-space-1);
    border-radius: var(--nb-radio-segmentado);
    background: var(--m3c-surface-container-highest);
  }

  .nb-segmento {
    flex: 1 1 5.5rem;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--nb-space-1);
    min-height: 2.25rem;
    padding: 0 var(--nb-space-2);
    border: none;
    border-radius: var(--nb-radio-segmento);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--nb-text-xs);
    font-weight: 600;
    cursor: pointer;
  }

  .nb-segmento[aria-selected='true'] {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
  }

  .nb-alcance-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
  }

  .nb-ficha-opcion {
    min-height: 2rem;
    padding: 0 var(--nb-space-3);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-control);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--nb-text-xs);
    font-weight: 600;
    cursor: pointer;
  }

  .nb-ficha-opcion[aria-pressed='true'] {
    border-color: transparent;
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  .nb-capitulos-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: var(--nb-space-2);
  }

  .nb-capitulos-rapido {
    display: flex;
    gap: var(--nb-space-2);
  }

  .nb-enlace-mini {
    border: none;
    background: transparent;
    color: var(--m3c-primary);
    font: inherit;
    font-size: var(--nb-text-xs);
    font-weight: 600;
    cursor: pointer;
    padding: 0;
  }

  .nb-capitulos-lista {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 12rem;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
  }

  .nb-cap-fila {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    padding: var(--nb-space-1) var(--nb-space-2);
    border-radius: var(--nb-radius-sm);
    font-size: var(--nb-text-xs);
    cursor: pointer;
  }

  .nb-cap-fila:hover {
    background: color-mix(in srgb, var(--m3c-on-surface) 6%, transparent);
  }

  .nb-campo-grupo {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
  }

  .nb-coste {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--nb-space-1) var(--nb-space-2);
    margin: 0;
    font-size: var(--nb-text-xs);
  }

  .nb-coste div {
    display: contents;
  }

  .nb-coste dt {
    color: var(--m3c-on-surface-variant);
  }

  .nb-coste dd {
    margin: 0;
    text-align: end;
    font-variant-numeric: tabular-nums;
  }

  .nb-cola {
    margin: 0;
    padding-inline-start: var(--nb-space-4);
    max-height: 8rem;
    overflow: auto;
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
  }

  .nb-ayuda {
    margin: 0;
    font-size: var(--nb-text-xs);
    color: var(--m3c-on-surface-variant);
    line-height: 1.45;
  }

  .nb-aviso-estado {
    margin: 0;
    padding: var(--nb-space-2) var(--nb-space-3);
    border-radius: var(--nb-radius-sm);
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-size: var(--nb-text-xs);
  }

  .nb-fallo {
    margin: 0;
    color: var(--m3c-error);
    font-size: var(--nb-text-xs);
  }

  .nb-acciones-fila {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
    align-items: center;
  }

  audio {
    inline-size: 100%;
  }
</style>
