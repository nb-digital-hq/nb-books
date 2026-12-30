<!--
  @component
  Ajustes: carcasa modular por secciones separada del plano del libro.
  Delega cada dominio a su sección dedicada bajo `src/lib/ui/ajustes/`.
-->
<script lang="ts" module>
  export type {
    AccionDeIa,
    AlcanceDeBorrado,
    EstadoDeIa,
    SeccionDeAjustes
  } from '../ajustes/tipos';
</script>

<script lang="ts">
  import '../ajustes/ajustes.css';
  import type {
    AiInstallProgress,
    AiModels,
    AvailabilityReport,
    ComponentStatus,
    CredentialStatus,
    DiagnosticsPackage,
    HealthReport,
    IndexingReport,
    LegalNotices,
    LibraryRootView,
    NetworkReport,
    Setting,
    SettingValue
  } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_AJUSTES } from '$lib/i18n/locales/ajustes';
  import { TEXTOS_DE_IA } from '$lib/i18n/locales/ia';

  import Icon from '../Icon.svelte';
  import SeccionAccesibilidadIdioma from '../ajustes/SeccionAccesibilidadIdioma.svelte';
  import SeccionApariencia from '../ajustes/SeccionApariencia.svelte';
  import SeccionBibliotecaAcerca from '../ajustes/SeccionBibliotecaAcerca.svelte';
  import SeccionModelosIa from '../ajustes/SeccionModelosIa.svelte';
  import SeccionRedIndice from '../ajustes/SeccionRedIndice.svelte';
  import SeccionVoz from '../ajustes/SeccionVoz.svelte';
  import {
    type AccionDeIa,
    type AlcanceDeBorrado,
    type EstadoDeIa,
    categoriaDe,
    SECCIONES_AJUSTES,
    type SeccionDeAjustes
  } from '../ajustes/tipos';
  import { hubAdministra } from '$core/ipc/hub';
  import AccesoHub from '../hub/AccesoHub.svelte';
  import SuiteHub from '../hub/SuiteHub.svelte';
  import Seccion from './Seccion.svelte';
  import SeccionAtajos from '../ajustes/SeccionAtajos.svelte';
  import Switch from '../Switch.svelte';
  import TelefonosPanel from './TelefonosPanel.svelte';

  interface Props {
    preferencias: Setting[];
    /** Avisa cuando está guardada, para quien tenga que esperarla. */
    alCambiar: (clave: string, valor: SettingValue) => unknown;
    /** Se va a oír una voz de prueba: lo que estuviera leyendo se calla. */
    alOirVoz?: () => void;
    esquemaOscuro?: boolean;
    etiquetas?: Readonly<Record<string, string>>;
    diagnostico?: DiagnosticsPackage | null;
    diagnosticoGuardado?: boolean;
    alPrepararDiagnostico?: () => void;
    alGuardarDiagnostico?: () => void;
    red?: NetworkReport | null;
    alRevocar?: (host: string, purpose: string) => void | Promise<void>;
    alAutorizarFuncion?: (funcion: 'metadata' | 'lookup' | 'ai') => void;
    alAutorizarVoz?: () => void;
    credencial?: CredentialStatus | null;
    puntoDeVoz?: string | null;
    alGuardarCredencial?: (secreto: string) => void;
    alBorrarCredencial?: () => void;
    indice?: IndexingReport | null;
    indicePausado?: boolean;
    alPausarIndice?: (pausado: boolean) => void;
    alRehacerIndice?: () => void;
    raices?: LibraryRootView[];
    revisandoRaices?: boolean;
    revision?: AvailabilityReport | null;
    alRevisarRaices?: () => void;
    alReapuntarRaiz?: (rootId: string, ruta: string) => void;
    alExportarBiblioteca?: () => void;
    exportandoBiblioteca?: boolean;
    seccion?: SeccionDeAjustes;
    informe?: HealthReport | null;
    componentes?: ComponentStatus[];
    modelos?: AiModels | null;
    avanceDeModelo?: AiInstallProgress | null;
    modeloPideAutorizar?: string | null;
    falloDeModelo?: string | null;
    alDescargarModelo?: (id: string, host: string) => void;
    alAutorizarModelo?: (host: string) => void;
    alCancelarModelo?: () => void;
    alQuitarModelo?: (id: string) => void;
    alMedirModelo?: () => void;
    ia?: EstadoDeIa;
    alIa?: (accion: AccionDeIa, secreto?: string) => void;
    alQuitarReporte?: (id: number) => void;
    alBorrarDatos?: (alcance: AlcanceDeBorrado) => void;
    avisosLegales?: LegalNotices | null;
  }

  let {
    preferencias,
    alCambiar,
    alOirVoz,
    esquemaOscuro = false,
    etiquetas,
    diagnostico = null,
    diagnosticoGuardado = false,
    alPrepararDiagnostico,
    alGuardarDiagnostico,
    red = null,
    alAutorizarFuncion,
    alAutorizarVoz,
    credencial = null,
    puntoDeVoz = null,
    alGuardarCredencial,
    alBorrarCredencial,
    alRevocar,
    indice = null,
    indicePausado = false,
    alPausarIndice,
    alRehacerIndice,
    raices = [],
    revisandoRaices = false,
    revision = null,
    alRevisarRaices,
    alReapuntarRaiz,
    alExportarBiblioteca,
    exportandoBiblioteca = false,
    seccion = $bindable('apariencia'),
    informe = null,
    componentes = [],
    modelos = null,
    avanceDeModelo = null,
    modeloPideAutorizar = null,
    falloDeModelo = null,
    alDescargarModelo,
    alAutorizarModelo,
    alCancelarModelo,
    alQuitarModelo,
    alMedirModelo,
    ia = { proveedor: null, prueba: null, probando: false, envios: [], reportes: [] },
    alIa,
    alQuitarReporte,
    alBorrarDatos,
    avisosLegales = null
  }: Props = $props();

  let raiz: HTMLElement | undefined = $state();

  const categoriaActiva = $derived(categoriaDe(seccion));

  // Entrar en una categoría sube arriba; llegar a una sección concreta desde un
  // aviso («permisos», «voz») la trae a la vista dentro de su categoría.
  $effect(() => {
    const destino = seccion;
    if (destino === categoriaActiva) {
      raiz?.closest('main')?.scrollTo?.({ top: 0 });
      // La columna de contenido se desplaza por su cuenta: también sube.
      raiz?.querySelector('.nb-ajustes-contenido')?.scrollTo?.({ top: 0 });
      return;
    }
    requestAnimationFrame(() =>
      // El bloque no tiene caja (`display: contents`): se trae a la vista su
      // primera sección.
      raiz?.querySelector(`#nb-ajustes-${destino} > *`)?.scrollIntoView?.({ block: 'start' })
    );
  });

  // Con NB Hub vinculado, las copias automáticas, los modelos y los teléfonos se
  // gestionan allí. Sin NB Hub, todo sigue funcionando aquí.
  let gestionadoPorHub = $state(false);
  $effect(() => {
    let vigente = true;
    void hubAdministra()
      .then((v) => {
        if (vigente) gestionadoPorHub = v;
      })
      .catch(() => {});
    return () => {
      vigente = false;
    };
  });

  const t = $derived({
    ...TEXTOS_DE_AJUSTES[idioma()],
    ...TEXTOS_DE_IA[idioma()],
    ...etiquetas
  } as Record<string, string>);
  const texto = (clave: string): string => t[clave] ?? clave;

  const valores = $derived(
    new Map(preferencias.filter((p) => p.plane === 'application').map((p) => [p.key, p.value]))
  );
</script>

<div class="nb-ajustes" bind:this={raiz}>
  <nav class="nb-ajustes-nav" aria-label={texto('secciones')}>
    {#each SECCIONES_AJUSTES as [clave, icono, etiqueta] (clave)}
      <button
        class="nb-ajustes-destino"
        type="button"
        aria-current={categoriaActiva === clave ? 'true' : undefined}
        onclick={() => (seccion = clave)}
      >
        <Icon nombre={icono} tamano={18} />
        <span class="nb-ajustes-destino-texto">{texto(etiqueta)}</span>
      </button>
    {/each}
  </nav>

  <div class="nb-ajustes-contenido" aria-label={texto('region')}>
    <!-- El índice ya dice dónde se está: el título solo lo leen los lectores de
         pantalla, y el contenido sube para ganar espacio. -->
    <h1 class="nb-ajustes-titulo">{texto('region')}</h1>
    {#if categoriaActiva === 'apariencia'}
      <SeccionApariencia {valores} {texto} {alCambiar} />
      <Seccion titulo={texto('seguirEnBandeja')}>
        <div class="nb-fila">
          <span class="nb-ayuda">{texto('seguirEnBandejaAyuda')}</span><Switch
            etiqueta={texto('seguirEnBandeja')}
            activo={valores.get('seguir_en_bandeja') === true}
            alCambiar={(v) => alCambiar('seguir_en_bandeja', v)}
          />
        </div>
      </Seccion>
    {:else if categoriaActiva === 'accesibilidad'}
      <SeccionAccesibilidadIdioma {valores} {texto} {alCambiar} />
    {:else if categoriaActiva === 'biblioteca'}
      <SeccionBibliotecaAcerca
        seccion="biblioteca"
        {texto}
        diccionario={t}
        {raices}
        {revisandoRaices}
        {revision}
        {alRevisarRaices}
        {alReapuntarRaiz}
        {gestionadoPorHub}
      />
      <Seccion titulo={texto('sugerenciasEnInicio')}>
        <div class="nb-fila">
          <span class="nb-ayuda">{texto('sugerenciasEnInicioAyuda')}</span><Switch
            etiqueta={texto('sugerenciasEnInicio')}
            activo={valores.get('home_suggestions') !== false}
            alCambiar={(v) => alCambiar('home_suggestions', v)}
          />
        </div>
      </Seccion>
    {:else if categoriaActiva === 'almacenamiento'}
      <SeccionBibliotecaAcerca
        seccion="almacenamiento"
        {texto}
        diccionario={t}
        {alExportarBiblioteca}
        {exportandoBiblioteca}
        {alBorrarDatos}
        {informe}
        {componentes}
      />
    {:else if categoriaActiva === 'indice'}
      <SeccionRedIndice
        seccion="indice"
        {valores}
        {texto}
        {alCambiar}
        {indice}
        {indicePausado}
        {alPausarIndice}
        {alRehacerIndice}
      />
    {:else if categoriaActiva === 'voz'}
      <SeccionVoz
        {valores}
        {texto}
        {alCambiar}
        alOir={alOirVoz}
        {red}
        {credencial}
        {puntoDeVoz}
        {avanceDeModelo}
        {modeloPideAutorizar}
        {falloDeModelo}
        queSale={modelos?.models[0]?.whatIsSent ?? ''}
        {alAutorizarModelo}
        {alAutorizarVoz}
        {alGuardarCredencial}
        {alBorrarCredencial}
        {alDescargarModelo}
        {alCancelarModelo}
        {alQuitarModelo}
      />
    {:else if categoriaActiva === 'modelos'}
      {#if gestionadoPorHub}
        <Seccion titulo={texto('modelos')}>
          <p class="nb-ayuda" role="status">
            <strong>{texto('gestionadoEnHub')}</strong>. {texto('gestionadoEnHubAyuda')}
          </p>
        </Seccion>
      {:else}
        <SeccionModelosIa
          {valores}
          {texto}
          {alCambiar}
          {modelos}
          {avanceDeModelo}
          {modeloPideAutorizar}
          {falloDeModelo}
          {alDescargarModelo}
          {alAutorizarModelo}
          {alCancelarModelo}
          {alQuitarModelo}
          {alMedirModelo}
          {ia}
          {alIa}
          {alQuitarReporte}
        />
      {/if}
    {:else if categoriaActiva === 'privacidad'}
      <div id="nb-ajustes-red" class="nb-ajustes-bloque">
        <SeccionRedIndice
          seccion="red"
          {valores}
          {texto}
          {alCambiar}
          {red}
          {alRevocar}
          {alAutorizarFuncion}
          alIrASeccion={(destino) => (seccion = destino)}
        />
      </div>
      <div id="nb-ajustes-permisos" class="nb-ajustes-bloque">
        <SeccionRedIndice
          seccion="permisos"
          {valores}
          {texto}
          {alCambiar}
          {red}
          {alRevocar}
          {alAutorizarFuncion}
          alIrASeccion={(destino) => (seccion = destino)}
        />
      </div>
    {:else if categoriaActiva === 'atajos'}
      <SeccionAtajos {texto} />
    {:else if categoriaActiva === 'hub'}
      <AccesoHub />
      <SuiteHub />
    {:else if categoriaActiva === 'telefonos'}
      <Seccion titulo={texto('movilSeccion')}>
        {#if gestionadoPorHub}
          <p class="nb-ayuda" role="status">
            <strong>{texto('gestionadoEnHub')}</strong>. {texto('gestionadoEnHubAyuda')}
          </p>
        {:else}
          <TelefonosPanel {texto} />
        {/if}
      </Seccion>
    {:else if categoriaActiva === 'acerca'}
      <SeccionBibliotecaAcerca
        seccion="acerca"
        {texto}
        diccionario={t}
        {informe}
        {componentes}
        {avisosLegales}
      />
      <div id="nb-ajustes-diagnostico" class="nb-ajustes-bloque">
        <SeccionBibliotecaAcerca
          seccion="diagnostico"
          {texto}
          diccionario={t}
          {informe}
          {componentes}
          {diagnostico}
          {diagnosticoGuardado}
          {alPrepararDiagnostico}
          {alGuardarDiagnostico}
        />
      </div>
    {/if}
  </div>
</div>
