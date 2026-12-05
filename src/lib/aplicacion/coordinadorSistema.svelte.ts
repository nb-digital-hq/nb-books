/**
 * Coordinador reactivo de red, modelos de IA, proveedor externo, credenciales
 * de voz, raíces de biblioteca, indexación y diagnóstico.
 */
import {
  aiModels,
  aiProviderStatus,
  aiReports,
  aiSends,
  allowAiProvider,
  allowLookupHost,
  allowModelHost,
  allowSpeechHost,
  cancelAiModelInstall,
  clearAiCredential,
  clearAiReports,
  clearAiSends,
  clearSpeechCredential,
  diagnosticsPreview,
  elegirCarpetaDeRaiz,
  forgetAiReport,
  guardarBiblioteca,
  guardarDiagnostico,
  guardarReportesDeIa,
  indexingProgress,
  installAiModel,
  libraryRoots,
  networkReport,
  probeAiProvider,
  refreshAvailability,
  reindex,
  relocateLibraryRoot,
  revokeNetworkConsent,
  setAiCredential,
  setIndexingPaused,
  setSpeechCredential,
  speechCredentialStatus,
  speechEndpoint,
  uninstallAiModel,
  whatIsSent
} from '$core/ipc';
import type {
  AiInstallProgress,
  AiModels,
  AvailabilityReport,
  CredentialStatus,
  DiagnosticsPackage,
  IndexingReport,
  LibraryRootView,
  NetworkReport
} from '$lib/bindings';
import { textos } from '$lib/i18n';
import { type AccionDeIa, type EstadoDeIa, notificar } from '$ui';

export interface OpcionesCoordinadorSistema {
  avisarDeFallo: (causa: unknown) => void;
  alRecargarBiblioteca: () => void;
  alRefrescarEstadoDelIndice: () => Promise<void>;
}

export function crearCoordinadorSistema(opciones: OpcionesCoordinadorSistema) {
  let red = $state<NetworkReport | null>(null);
  let modelosDeIa = $state<AiModels | null>(null);
  let avanceDeModelo = $state<AiInstallProgress | null>(null);
  let modeloPideAutorizar = $state<string | null>(null);
  let modeloQueEspera = $state<string | null>(null);
  let falloDeModelo = $state<string | null>(null);

  let ia = $state<EstadoDeIa>({
    proveedor: null,
    prueba: null,
    probando: false,
    envios: [],
    reportes: []
  });

  let credencialDeVoz = $state<CredentialStatus | null>(null);
  let puntoDeVoz = $state<string | null>(null);
  let queSeEnviaAlConsultar = $state<string | null>(null);

  let raices = $state<LibraryRootView[]>([]);
  let revisandoRaices = $state(false);
  let revisionDeRaices = $state<AvailabilityReport | null>(null);

  let diagnostico = $state<DiagnosticsPackage | null>(null);
  let diagnosticoGuardado = $state(false);
  let exportandoBiblioteca = $state(false);

  let avanceDelIndice = $state<IndexingReport | null>(null);
  let indicePausado = $state(false);

  const T = () => textos();

  async function refrescarRed() {
    try {
      red = await networkReport();
    } catch {
      red = null;
    }
  }

  async function refrescarModelos() {
    try {
      modelosDeIa = await aiModels();
    } catch {
      modelosDeIa = null;
    }
  }

  async function refrescarProveedorDeIa() {
    try {
      ia.proveedor = await aiProviderStatus();
      ia.envios = await aiSends(50);
      ia.reportes = await aiReports(50);
    } catch {
      ia.proveedor = null;
      ia.envios = [];
      ia.reportes = [];
    }
  }

  async function refrescarCredencialDeVoz() {
    try {
      puntoDeVoz = await speechEndpoint();
    } catch {
      puntoDeVoz = null;
    }
    try {
      credencialDeVoz = await speechCredentialStatus();
    } catch {
      credencialDeVoz = null;
    }
  }

  async function refrescarRaices() {
    try {
      raices = await libraryRoots();
    } catch {
      raices = [];
    }
  }

  async function refrescarAvanceDelIndice() {
    try {
      avanceDelIndice = await indexingProgress();
    } catch {
      avanceDelIndice = null;
    }
  }

  async function refrescarQueSeEnviaAlConsultar() {
    try {
      queSeEnviaAlConsultar = await whatIsSent('lookup');
    } catch {
      queSeEnviaAlConsultar = null;
    }
  }

  async function accionDeIa(accion: AccionDeIa, secreto = '') {
    const aviso = {
      guardarClave: T().avisos.credencialGuardada,
      borrarClave: T().avisos.credencialBorrada,
      borrarEnvios: T().avisos.enviosDeIaBorrados,
      borrarReportes: T().avisos.reportesDeIaBorrados
    }[accion as string];
    ia.prueba = null;
    if (accion === 'descartarPrueba') return;
    try {
      if (accion === 'autorizarYProbar') await allowAiProvider().then(refrescarRed);
      if (accion === 'guardarClave') await setAiCredential(secreto);
      if (accion === 'borrarClave') await clearAiCredential();
      if (accion === 'borrarEnvios') await clearAiSends();
      if (accion === 'borrarReportes') await clearAiReports();
      if (accion === 'exportarReportes') {
        const nombre = `nb-books-avisos-de-ia-${new Date().toISOString().slice(0, 10)}.json`;
        if (await guardarReportesDeIa(nombre, T().ajustes.guardarAvisosDeIa)) {
          notificar.exito(T().avisos.reportesDeIaGuardados);
        }
      }
      if (accion === 'probar' || accion === 'autorizarYProbar') {
        ia.probando = true;
        ia.prueba = await probeAiProvider();
      }
      await refrescarProveedorDeIa();
      if (aviso) notificar.exito(aviso);
    } catch (e) {
      opciones.avisarDeFallo(e);
    } finally {
      ia.probando = false;
    }
  }

  async function quitarReporteDeIa(id: number) {
    try {
      await forgetAiReport(id);
      await refrescarProveedorDeIa();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  function alTerminarUnModelo({
    modelId,
    outcome,
    host,
    reasonCode
  }: {
    modelId: string;
    outcome: string;
    host: string | null;
    reasonCode: string | null;
  }) {
    avanceDeModelo = null;
    if (outcome === 'installed') notificar.exito(T().avisos.modeloInstalado);
    if (outcome === 'cancelled') notificar.informacion(T().avisos.modeloCancelado);
    if (outcome === 'needsConsent' && host) {
      modeloPideAutorizar = host;
      modeloQueEspera = modelId;
    }
    if (outcome === 'failed') falloDeModelo = reasonCode ?? 'INTERNAL';
    void refrescarModelos();
  }

  async function descargarModelo(id: string, host: string) {
    falloDeModelo = null;
    modeloPideAutorizar = null;
    try {
      await allowModelHost(host);
      await installAiModel(id);
      await refrescarModelos();
      await refrescarRed();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function autorizarModeloYSeguir(host: string) {
    const id = modeloQueEspera;
    modeloPideAutorizar = null;
    modeloQueEspera = null;
    if (!id) return;
    try {
      await allowModelHost(host);
      await installAiModel(id);
      await refrescarModelos();
      await refrescarRed();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function quitarModelo(id: string) {
    falloDeModelo = null;
    try {
      await uninstallAiModel(id);
      await refrescarModelos();
      notificar.exito(T().avisos.modeloQuitado);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function cancelarModelo() {
    try {
      await cancelAiModelInstall();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function autorizarConsulta(host: string, alReintentar: () => void) {
    try {
      await allowLookupHost(host);
      await refrescarRed();
      notificar.exito(T().avisos.permisoConcedido, host);
      alReintentar();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function revocarPermiso(host: string, purpose: string) {
    try {
      await revokeNetworkConsent(host, purpose);
      await refrescarRed();
      notificar.exito(T().avisos.permisoRevocado, host);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function guardarCredencialDeVoz(secreto: string) {
    try {
      await setSpeechCredential(secreto);
      await refrescarCredencialDeVoz();
      notificar.exito(T().avisos.credencialGuardada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function borrarCredencialDeVoz() {
    try {
      await clearSpeechCredential();
      await refrescarCredencialDeVoz();
      notificar.exito(T().avisos.credencialBorrada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function autorizarVoz(hostMostrado: string) {
    try {
      await allowSpeechHost();
      await refrescarRed();
      notificar.exito(T().avisos.permisoConcedido, hostMostrado);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function prepararDiagnostico() {
    diagnosticoGuardado = false;
    try {
      diagnostico = await diagnosticsPreview();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function guardarElDiagnostico() {
    try {
      const nombre = `nb-books-diagnostico-${new Date().toISOString().slice(0, 10)}.json`;
      diagnosticoGuardado = await guardarDiagnostico(nombre, T().ajustes.guardarDiagnostico);
      if (diagnosticoGuardado) notificar.exito(T().avisos.diagnosticoGuardado);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function exportarBiblioteca() {
    if (exportandoBiblioteca) return;
    exportandoBiblioteca = true;
    try {
      const nombre = `nb-books-biblioteca-${new Date().toISOString().slice(0, 10)}.json`;
      const documentos = await guardarBiblioteca(nombre, T().ajustes.exportarBoton);
      if (documentos !== null) notificar.exito(T().avisos.bibliotecaExportada, String(documentos));
    } catch (e) {
      opciones.avisarDeFallo(e);
    } finally {
      exportandoBiblioteca = false;
    }
  }

  async function rehacerIndice() {
    try {
      const encoladas = await reindex();
      notificar.exito(T().avisos.indiceEncolado, `${encoladas}`);
      await refrescarAvanceDelIndice();
      await opciones.alRefrescarEstadoDelIndice();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function pausarIndice(pausado: boolean) {
    try {
      await setIndexingPaused(pausado);
      indicePausado = pausado;
      await refrescarAvanceDelIndice();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function revisarRaices() {
    revisandoRaices = true;
    try {
      revisionDeRaices = await refreshAvailability();
      await refrescarRaices();
      opciones.alRecargarBiblioteca();
    } catch (e) {
      opciones.avisarDeFallo(e);
    } finally {
      revisandoRaices = false;
    }
  }

  async function reapuntarRaiz(rootId: string) {
    const carpeta = await elegirCarpetaDeRaiz();
    if (!carpeta) return;
    revisandoRaices = true;
    try {
      revisionDeRaices = await relocateLibraryRoot(rootId, carpeta);
      await refrescarRaices();
      opciones.alRecargarBiblioteca();
      notificar.exito(T().avisos.raizReapuntada, `${revisionDeRaices.available}`);
    } catch (e) {
      opciones.avisarDeFallo(e);
    } finally {
      revisandoRaices = false;
    }
  }

  return {
    get red() {
      return red;
    },
    get modelosDeIa() {
      return modelosDeIa;
    },
    get avanceDeModelo() {
      return avanceDeModelo;
    },
    set avanceDeModelo(v: AiInstallProgress | null) {
      avanceDeModelo = v;
    },
    get modeloPideAutorizar() {
      return modeloPideAutorizar;
    },
    get falloDeModelo() {
      return falloDeModelo;
    },
    get ia() {
      return ia;
    },
    get credencialDeVoz() {
      return credencialDeVoz;
    },
    get puntoDeVoz() {
      return puntoDeVoz;
    },
    get queSeEnviaAlConsultar() {
      return queSeEnviaAlConsultar;
    },
    get raices() {
      return raices;
    },
    get revisandoRaices() {
      return revisandoRaices;
    },
    get revisionDeRaices() {
      return revisionDeRaices;
    },
    set revisionDeRaices(v: AvailabilityReport | null) {
      revisionDeRaices = v;
    },
    get diagnostico() {
      return diagnostico;
    },
    get diagnosticoGuardado() {
      return diagnosticoGuardado;
    },
    get exportandoBiblioteca() {
      return exportandoBiblioteca;
    },
    get avanceDelIndice() {
      return avanceDelIndice;
    },
    get indicePausado() {
      return indicePausado;
    },
    refrescarRed,
    refrescarModelos,
    refrescarProveedorDeIa,
    refrescarCredencialDeVoz,
    refrescarRaices,
    refrescarAvanceDelIndice,
    refrescarQueSeEnviaAlConsultar,
    accionDeIa,
    quitarReporteDeIa,
    alTerminarUnModelo,
    descargarModelo,
    autorizarModeloYSeguir,
    quitarModelo,
    cancelarModelo,
    autorizarConsulta,
    revocarPermiso,
    guardarCredencialDeVoz,
    borrarCredencialDeVoz,
    autorizarVoz,
    prepararDiagnostico,
    guardarElDiagnostico,
    exportarBiblioteca,
    rehacerIndice,
    pausarIndice,
    revisarRaices,
    reapuntarRaiz
  };
}
