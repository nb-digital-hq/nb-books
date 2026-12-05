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
    SECCIONES_AJUSTES,
    type SeccionDeAjustes
  } from '../ajustes/tipos';
  import AccesoHub from '../hub/AccesoHub.svelte';
  import Seccion from './Seccion.svelte';
  import SeccionAtajos from '../ajustes/SeccionAtajos.svelte';
  import Switch from '../Switch.svelte';
  import TelefonosPanel from './TelefonosPanel.svelte';

  interface Props {
    preferencias: Setting[];
    alCambiar: (clave: string, valor: SettingValue) => void;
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
    ia?: EstadoDeIa;
    alIa?: (accion: AccionDeIa, secreto?: string) => void;
    alQuitarReporte?: (id: number) => void;
    alBorrarDatos?: (alcance: AlcanceDeBorrado) => void;
    avisosLegales?: LegalNotices | null;
  }

  let {
    preferencias,
    alCambiar,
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
    ia = { proveedor: null, prueba: null, probando: false, envios: [], reportes: [] },
    alIa,
    alQuitarReporte,
    alBorrarDatos,
    avisosLegales = null
  }: Props = $props();

  let raiz: HTMLElement | undefined = $state();

  $effect(() => {
    void seccion;
    raiz?.closest('main')?.scrollTo?.({ top: 0 });
  });

  const t = $derived({
    ...TEXTOS_DE_AJUSTES[idioma()],
    ...TEXTOS_DE_IA[idioma()],
    ...etiquetas
  } as Record<string, string>);
  const texto = (clave: string): string => t[clave] ?? clave;

  const categoriaActiva = $derived(
    seccion === 'indice'
      ? 'almacenamiento'
      : seccion === 'accesibilidad' || seccion === 'idioma'
        ? 'apariencia'
        : seccion === 'actualizaciones'
          ? 'acerca'
          : seccion
  );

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
      <SeccionAccesibilidadIdioma {valores} {texto} {alCambiar} />
    {:else if seccion === 'voz'}
      <SeccionVoz
        {valores}
        {texto}
        {alCambiar}
        {red}
        {credencial}
        {puntoDeVoz}
        {avanceDeModelo}
        {alAutorizarVoz}
        {alGuardarCredencial}
        {alBorrarCredencial}
        {alDescargarModelo}
        {alCancelarModelo}
        {alQuitarModelo}
      />
    {:else if seccion === 'modelos'}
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
        {ia}
        {alIa}
        {alQuitarReporte}
      />
    {:else if seccion === 'red' || seccion === 'permisos'}
      <SeccionRedIndice
        {seccion}
        {valores}
        {texto}
        {alCambiar}
        {red}
        {alRevocar}
        {alAutorizarFuncion}
        alIrASeccion={(destino) => (seccion = destino)}
        {indice}
        {indicePausado}
        {alPausarIndice}
        {alRehacerIndice}
      />
    {:else if seccion === 'atajos'}
      <SeccionAtajos {texto} />
    {:else if seccion === 'hub'}
      <AccesoHub />
    {:else if seccion === 'telefonos'}
      <Seccion titulo={texto('movilSeccion')}>
        <TelefonosPanel {texto} />
      </Seccion>
    {:else if categoriaActiva === 'biblioteca' || categoriaActiva === 'almacenamiento' || categoriaActiva === 'acerca' || categoriaActiva === 'diagnostico'}
      <SeccionBibliotecaAcerca
        seccion={categoriaActiva}
        {texto}
        diccionario={t}
        {raices}
        {revisandoRaices}
        {revision}
        {alRevisarRaices}
        {alReapuntarRaiz}
        {alExportarBiblioteca}
        {exportandoBiblioteca}
        {alBorrarDatos}
        {informe}
        {componentes}
        {diagnostico}
        {diagnosticoGuardado}
        {alPrepararDiagnostico}
        {alGuardarDiagnostico}
        {avisosLegales}
      />
      {#if categoriaActiva === 'almacenamiento'}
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
      {:else if categoriaActiva === 'biblioteca'}
        <Seccion titulo={texto('sugerenciasEnInicio')}>
          <div class="nb-fila">
            <span class="nb-fila-texto">{texto('sugerenciasEnInicioAyuda')}</span><Switch
              etiqueta={texto('sugerenciasEnInicio')}
              activo={valores.get('home_suggestions') !== false}
              alCambiar={(v) => alCambiar('home_suggestions', v)}
            />
          </div>
        </Seccion>
      {/if}
    {/if}
  </div>
</div>
