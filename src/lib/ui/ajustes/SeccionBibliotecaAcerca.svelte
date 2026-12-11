<!--
  @component
  Secciones de Biblioteca (raíces, exportación, borrado) y Acerca de (versión,
  actualizaciones, estado del runtime, diagnóstico y avisos legales).
-->
<script lang="ts">
  import licenciasFuentes from '../../../../static/fuentes/LICENCIAS.md?raw';
  import {
    cambiarFrecuenciaCopia,
    consultarFrecuenciaCopia,
    elegirCarpetaCopiaAutomatica,
    escucharEvento,
    type EstadoCopia,
    estadoCopiaAutomatica,
    type FrecuenciaCopia
  } from '$core/ipc/hub';
  import {
    clearAnnotationsAndNotes,
    clearLibrary,
    clearReadingHistory,
    legalNotices
  } from '$core/ipc/datos';
  import type {
    AvailabilityReport,
    ComponentStatus,
    DiagnosticsPackage,
    HealthReport,
    LegalNotices,
    LibraryRootView
  } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { traducirError } from '$lib/i18n/errores';

  import Button from '../Button.svelte';
  import Dialogo from '../Dialogo.svelte';
  import Icon from '../Icon.svelte';
  import Logo from '../Logo.svelte';
  import Spinner from '../Spinner.svelte';
  import ActualizacionPanel from '../vistas/ActualizacionPanel.svelte';
  import Seccion from '../vistas/Seccion.svelte';
  import type { AlcanceDeBorrado } from './tipos';

  interface Props {
    seccion: 'biblioteca' | 'almacenamiento' | 'acerca' | 'diagnostico';
    texto: (clave: string) => string;
    diccionario: Record<string, string>;
    raices?: LibraryRootView[];
    revisandoRaices?: boolean;
    revision?: AvailabilityReport | null;
    alRevisarRaices?: () => void;
    alReapuntarRaiz?: (rootId: string, ruta: string) => void;
    alExportarBiblioteca?: () => void;
    exportandoBiblioteca?: boolean;
    alBorrarDatos?: (alcance: AlcanceDeBorrado) => void;
    informe?: HealthReport | null;
    componentes?: ComponentStatus[];
    diagnostico?: DiagnosticsPackage | null;
    diagnosticoGuardado?: boolean;
    alPrepararDiagnostico?: () => void;
    alGuardarDiagnostico?: () => void;
    avisosLegales?: LegalNotices | null;
    /** NB Hub vinculado: las copias automáticas se gestionan allí. */
    gestionadoPorHub?: boolean;
  }

  let {
    seccion,
    gestionadoPorHub = false,
    texto,
    diccionario,
    raices = [],
    revisandoRaices = false,
    revision = null,
    alRevisarRaices,
    alReapuntarRaiz,
    alExportarBiblioteca,
    exportandoBiblioteca = false,
    alBorrarDatos,
    informe = null,
    componentes = [],
    diagnostico = null,
    diagnosticoGuardado = false,
    alPrepararDiagnostico,
    alGuardarDiagnostico,
    avisosLegales = null
  }: Props = $props();

  let confirmandoBorrado = $state<AlcanceDeBorrado | null>(null);
  let borrandoDatos = $state(false);
  let borradoReciente = $state<AlcanceDeBorrado | null>(null);
  let falloDeBorrado = $state<string | null>(null);

  let avisosCargados = $state<LegalNotices | null>(null);
  let avisoAbierto = $state<'fuentes' | 'terceros' | null>(null);
  const textoLegal = (contenido: string) =>
    contenido
      .split(/\r?\n/)
      .filter((linea) => !/^(?:```\w*\s*|\s*\|(?:\s*[-:]+\s*\|)+\s*)$/.test(linea))
      .map((linea) => {
        const limpia = linea
          .replace(/^#{1,6}\s+/, '')
          .replace(/\*\*(.*?)\*\*/g, '$1')
          .replace(/`([^`]+)`/g, '$1')
          .replace(/\[([^\]]+)\]\([^)]+\)/g, '$1');
        return /^\s*\|.*\|\s*$/.test(limpia)
          ? limpia
              .split('|')
              .slice(1, -1)
              .map((celda) => celda.trim())
              .join(' · ')
          : limpia;
      })
      .join('\n');
  const avisosMostrados = $derived(avisosLegales ?? avisosCargados);
  let frecuenciaCopia = $state<FrecuenciaCopia | null>(null);
  let estadoCopia = $state<EstadoCopia | null>(null);
  let guardandoFrecuencia = $state(false);

  async function cargarCopias() {
    try {
      const [frec, est] = await Promise.all([consultarFrecuenciaCopia(), estadoCopiaAutomatica()]);
      frecuenciaCopia = frec;
      estadoCopia = est;
    } catch {
      // Si el runtime simulado no expone el recurso, se oculta sin romper Ajustes.
    }
  }

  async function actualizarFrecuencia(dias: number) {
    if (!frecuenciaCopia || guardandoFrecuencia || frecuenciaCopia.cadaDias === dias) return;
    guardandoFrecuencia = true;
    try {
      const res = await cambiarFrecuenciaCopia(frecuenciaCopia.revision, dias);
      frecuenciaCopia = res.frecuencia;
      estadoCopia = await estadoCopiaAutomatica().catch(() => estadoCopia);
    } catch {
      await cargarCopias();
    } finally {
      guardandoFrecuencia = false;
    }
  }

  async function elegirCarpetaDeCopia() {
    if (guardandoFrecuencia) return;
    guardandoFrecuencia = true;
    try {
      const siguiente = await elegirCarpetaCopiaAutomatica(texto('copiasAutoElegirCarpeta'));
      if (siguiente) estadoCopia = siguiente;
    } finally {
      guardandoFrecuencia = false;
    }
  }

  $effect(() => {
    if (seccion !== 'biblioteca') return;
    let activo = true;
    let soltar: (() => void) | undefined;
    void (async () => {
      soltar = await escucharEvento<FrecuenciaCopia | null>('copia:frecuencia', (valor) => {
        if (!activo) return;
        if (valor) frecuenciaCopia = valor;
        void estadoCopiaAutomatica()
          .then((est) => {
            if (activo) estadoCopia = est;
          })
          .catch(() => {});
      });
      if (!activo) {
        soltar();
        return;
      }
      await cargarCopias();
    })().catch(() => {});
    return () => {
      activo = false;
      soltar?.();
    };
  });

  async function cargarAvisosLegales() {
    if (avisosMostrados) return;
    try {
      avisosCargados = await legalNotices();
    } catch {
      // Si el entorno simulado no implementa el comando, no rompe la vista.
    }
  }

  $effect(() => {
    if (seccion === 'acerca' && !avisosMostrados) {
      void cargarAvisosLegales();
    }
  });

  async function ejecutarBorrado(alcance: AlcanceDeBorrado) {
    if (borrandoDatos) return;
    borrandoDatos = true;
    borradoReciente = null;
    falloDeBorrado = null;
    try {
      if (alcance === 'historial') await clearReadingHistory();
      else if (alcance === 'anotaciones') await clearAnnotationsAndNotes();
      else await clearLibrary();
      confirmandoBorrado = null;
      borradoReciente = alcance;
      alBorrarDatos?.(alcance);
    } catch (e) {
      falloDeBorrado = traducirError(e);
    } finally {
      borrandoDatos = false;
    }
  }

  function etiquetaDeEstado(componente: ComponentStatus): string {
    const porMotivo = componente.reasonCode
      ? diccionario[`motivo-${componente.reasonCode}`]
      : undefined;
    return porMotivo ?? texto(`estado-${componente.state}`);
  }
</script>

{#if seccion === 'biblioteca'}
  <Seccion titulo={texto('biblioteca')}>
    <p class="nb-ayuda">{texto('bibliotecaAyuda')}</p>

    {#if raices.length === 0}
      <p class="nb-ayuda">{texto('sinRaices')}</p>
    {:else}
      <ul class="nb-lista-ajustes">
        {#each raices.filter((r) => r.kind !== 'managed' || r.files > 0) as raiz (raiz.id)}
          <li class="nb-fila">
            <span class="nb-fila-texto">
              {raiz.name}
              <span class="nb-ayuda">
                {raiz.path ?? texto('raizSinLocalizar')}
              </span>
              <span class="nb-ayuda">
                {#if raiz.missing > 0}
                  <Icon nombre="noDisponible" tamano={13} />
                  {raiz.missing}
                  {texto('deAusentes')}
                  {raiz.files}
                {:else}
                  {new Intl.NumberFormat(idioma()).format(raiz.files)}
                  {texto('archivosAqui')}
                {/if}
              </span>
            </span>
            {#if raiz.kind === 'referenced'}
              <Button
                onclick={() => alReapuntarRaiz?.(raiz.id, '')}
                deshabilitado={revisandoRaices}
              >
                {texto('reapuntar')}
              </Button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}

    <div class="nb-acciones-diagnostico">
      <Button onclick={() => alRevisarRaices?.()} deshabilitado={revisandoRaices}>
        {texto('revisar')}
      </Button>
      {#if revisandoRaices}
        <span class="nb-ayuda" role="status">
          <Spinner etiqueta={texto('revisando')} enLinea />
          {texto('revisando')}
        </span>
      {/if}
    </div>

    {#if revision}
      <p class="nb-ayuda" role="status">
        {revision.available}
        {texto('deDisponibles')}
        {revision.checked}{revision.missing > 0 ? `. ${revision.missing} ${texto('ausentes')}` : ''}
      </p>
    {/if}
  </Seccion>

  <Seccion titulo={texto('copiasAuto')}>
    {#if gestionadoPorHub}
      <p class="nb-ayuda" role="status">
        <strong>{texto('gestionadoEnHub')}</strong>. {texto('gestionadoEnHubAyuda')}
      </p>
    {:else}
      <p class="nb-ayuda">{texto('copiasAutoAyuda')}</p>
      {#if frecuenciaCopia}
        <div class="nb-acciones-diagnostico" role="group" aria-label={texto('copiasAuto')}>
          {#each [{ dias: 0, clave: 'copiasAutoNunca' }, { dias: 1, clave: 'copiasAutoDiaria' }, { dias: 7, clave: 'copiasAutoSemanal' }, { dias: 30, clave: 'copiasAutoMensual' }] as op (op.dias)}
            <Button
              variante={frecuenciaCopia.cadaDias === op.dias ? 'primario' : 'secundario'}
              deshabilitado={guardandoFrecuencia}
              onclick={() => void actualizarFrecuencia(op.dias)}
            >
              {texto(op.clave)}
            </Button>
          {/each}
        </div>
      {/if}
      {#if estadoCopia}
        <p class="nb-ayuda">
          {texto('copiasAutoCarpeta')}: {estadoCopia.carpeta ?? '—'}
        </p>
        <p class="nb-ayuda">
          {texto('copiasAutoUltima')}: {estadoCopia.ultima ?? texto('copiasAutoSinUltima')}
        </p>
        <div class="nb-acciones-diagnostico">
          <Button deshabilitado={guardandoFrecuencia} onclick={() => void elegirCarpetaDeCopia()}>
            {texto('copiasAutoElegirCarpeta')}
          </Button>
        </div>
      {/if}
    {/if}
  </Seccion>
{:else if seccion === 'almacenamiento'}
  <Seccion titulo={texto('exportar')}>
    <p class="nb-ayuda">{texto('exportarAyuda')}</p>
    <p class="nb-ayuda">{texto('exportarAudioAviso')}</p>
    <div class="nb-acciones-diagnostico">
      <Button
        variante="primario"
        onclick={() => alExportarBiblioteca?.()}
        deshabilitado={exportandoBiblioteca}
      >
        {exportandoBiblioteca ? texto('exportando') : texto('exportarBoton')}
      </Button>
    </div>
  </Seccion>

  <Seccion titulo={texto('borrarDatos')}>
    <p class="nb-ayuda">{texto('borrarDatosAyuda')}</p>

    {#each [{ alcance: 'historial' as const, titulo: texto('borrarHistorialTitulo'), explicacion: texto('borrarHistorialExplicacion'), boton: texto('borrarHistorialBoton'), hecho: texto('borrarHistorialHecho') }, { alcance: 'anotaciones' as const, titulo: texto('borrarAnotacionesTitulo'), explicacion: texto('borrarAnotacionesExplicacion'), boton: texto('borrarAnotacionesBoton'), hecho: texto('borrarAnotacionesHecho') }, { alcance: 'biblioteca' as const, titulo: texto('borrarBibliotecaTitulo'), explicacion: texto('borrarBibliotecaExplicacion'), boton: texto('borrarBibliotecaBoton'), hecho: texto('borrarBibliotecaHecho') }] as opcion (opcion.alcance)}
      <div class="nb-modelo">
        <div class="nb-modelo-cabecera">
          <p class="nb-modelo-nombre">{opcion.titulo}</p>
        </div>
        <p class="nb-ayuda">{opcion.explicacion}</p>
        {#if confirmandoBorrado === opcion.alcance}
          <div class="nb-modelo-confirmar" role="region" aria-label={opcion.boton}>
            <p class="nb-ayuda">{texto('borrarConfirmarPregunta')}</p>
            <div class="nb-acciones-diagnostico">
              <Button
                variante="peligro"
                deshabilitado={borrandoDatos}
                onclick={() => void ejecutarBorrado(opcion.alcance)}
              >
                {texto('borrarConfirmarBoton')}
              </Button>
              <Button
                deshabilitado={borrandoDatos}
                onclick={() => {
                  confirmandoBorrado = null;
                }}
              >
                {texto('borrarCancelarBoton')}
              </Button>
            </div>
          </div>
        {:else}
          <div class="nb-acciones-diagnostico">
            <Button
              variante="peligro"
              deshabilitado={borrandoDatos}
              onclick={() => {
                borradoReciente = null;
                falloDeBorrado = null;
                confirmandoBorrado = opcion.alcance;
              }}
            >
              {opcion.boton}
            </Button>
          </div>
        {/if}
        {#if borradoReciente === opcion.alcance}
          <p class="nb-ayuda" role="status">{opcion.hecho}</p>
        {/if}
      </div>
    {/each}

    {#if falloDeBorrado}
      <p class="nb-ayuda" role="alert">{falloDeBorrado}</p>
    {/if}
  </Seccion>
{:else if seccion === 'acerca'}
  <Seccion titulo={texto('acercaDe')}>
    <div class="nb-acerca">
      <Logo tamano="4.5rem" />
      <div class="nb-acerca-texto">
        <p class="nb-acerca-nombre">{texto('aplicacion')}</p>
        {#if informe}
          <p class="nb-ayuda nb-selectable">
            {texto('version')}
            {informe.version}
          </p>
        {/if}
      </div>
    </div>
    <p class="nb-ayuda">{texto('acercaDescripcion')}</p>
    <div class="nb-acciones-diagnostico">
      <Button variante="contorno" onclick={() => (avisoAbierto = 'fuentes')}>
        {texto('licenciasFuentes')}
      </Button>
      <Button
        variante="contorno"
        onclick={() => {
          avisoAbierto = 'terceros';
          void cargarAvisosLegales();
        }}>{texto('avisosLegales')}</Button
      >
    </div>
  </Seccion>
  <Seccion titulo={texto('actualizaciones')}>
    <ActualizacionPanel {texto} />
  </Seccion>
{:else if seccion === 'diagnostico'}
  <Seccion titulo={texto('estadoDelRuntime')}>
    {#if informe}<p class="nb-ayuda">{texto('esquema')} {informe.schemaVersion}</p>{/if}
    <p class="nb-ayuda">{texto('estadoAyuda')}</p>
    <ul class="nb-lista-ajustes">
      {#each componentes as componente (componente.component)}
        <li class="nb-fila">
          <span class="nb-fila-texto">{texto(`componente-${componente.component}`)}</span>
          <span class="nb-estado" data-state={componente.state}>
            {etiquetaDeEstado(componente)}
          </span>
        </li>
      {/each}
    </ul>
  </Seccion>

  <Seccion titulo={texto('diagnostico')}>
    <p class="nb-ayuda">{texto('queLleva')}</p>

    <div class="nb-acciones-diagnostico">
      <Button onclick={() => alPrepararDiagnostico?.()}>{texto('verDiagnostico')}</Button>
      {#if diagnostico}
        <Button variante="primario" onclick={() => alGuardarDiagnostico?.()}>
          {texto('guardarDiagnostico')}
        </Button>
      {/if}
    </div>

    {#if diagnosticoGuardado}
      <p class="nb-ayuda" role="status">{texto('guardado')}</p>
    {/if}

    {#if diagnostico}
      {#if diagnostico.log.length === 0}
        <p class="nb-ayuda">{texto('registroVacio')}</p>
      {:else}
        {#if diagnostico.omittedLines > 0}
          <p class="nb-ayuda">
            {diagnostico.omittedLines}
            {texto('lineasOmitidas')}
          </p>
        {/if}
        <pre class="nb-registro nb-selectable">{diagnostico.log.join('\n')}</pre>
      {/if}
    {/if}
  </Seccion>
{/if}

<Dialogo
  titulo={texto(avisoAbierto === 'fuentes' ? 'licenciasFuentes' : 'avisosLegales')}
  abierto={avisoAbierto !== null}
  cerrar={() => (avisoAbierto = null)}
  etiquetaCerrar={texto('cerrarAvisos')}
>
  {#if avisoAbierto === 'fuentes'}
    <pre class="nb-registro nb-selectable">{textoLegal(licenciasFuentes)}</pre>
  {:else if !avisosMostrados}
    <div class="nb-acciones-diagnostico">
      <Button onclick={cargarAvisosLegales}>{texto('verAvisosLegales')}</Button>
    </div>
  {:else}
    <p class="nb-subtitulo">{texto('avisoApache')}</p>
    <pre class="nb-registro nb-selectable">{avisosMostrados.notice}</pre>

    <p class="nb-subtitulo">{texto('licenciaDelProyecto')}</p>
    <pre class="nb-registro nb-selectable">{avisosMostrados.license}</pre>

    <p class="nb-subtitulo">{texto('avisosDeTerceros')}</p>
    <pre class="nb-registro nb-selectable">{textoLegal(avisosMostrados.thirdParty)}</pre>
  {/if}
</Dialogo>
