<!--
  @component
  Sección de Modelos e Inteligencia Artificial de Ajustes: modelos locales,
  límites de recursos, proveedor externo opcional, registro de envíos y reportes.
-->
<script lang="ts">
  import type { AiInstallProgress, AiModels, SettingValue } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { traducirError } from '$lib/i18n/errores';

  import Button from '../Button.svelte';
  import Field from '../Field.svelte';
  import Icon from '../Icon.svelte';
  import Seccion from '../vistas/Seccion.svelte';
  import AvisosDeDescarga from './AvisosDeDescarga.svelte';
  import PruebaDeVelocidad from './PruebaDeVelocidad.svelte';
  import {
    type AccionDeIa,
    type EstadoDeIa,
    GENERADORES_DE_IA,
    hilosOfrecidos,
    MEMORIAS_DE_IA,
    PROTOCOLOS_DE_IA
  } from './tipos';

  interface Props {
    valores: ReadonlyMap<string, SettingValue>;
    texto: (clave: string) => string;
    alCambiar: (clave: string, valor: SettingValue) => void;
    modelos?: AiModels | null;
    avanceDeModelo?: AiInstallProgress | null;
    modeloPideAutorizar?: string | null;
    falloDeModelo?: string | null;
    alDescargarModelo?: (id: string, host: string) => void;
    alAutorizarModelo?: (host: string) => void;
    alCancelarModelo?: () => void;
    alQuitarModelo?: (id: string) => void;
    /** Se repitió una prueba de velocidad: hay que volver a leer la lista. */
    alMedirModelo?: () => void;
    ia: EstadoDeIa;
    alIa?: (accion: AccionDeIa, secreto?: string) => void;
    alQuitarReporte?: (id: number) => void;
  }

  let {
    valores,
    texto,
    alCambiar,
    modelos = null,
    avanceDeModelo = null,
    modeloPideAutorizar = null,
    falloDeModelo = null,
    alDescargarModelo,
    alAutorizarModelo,
    alCancelarModelo,
    alQuitarModelo,
    alMedirModelo,
    ia,
    alIa,
    alQuitarReporte
  }: Props = $props();

  const cadena = (clave: string, defecto: string) => {
    const v = valores.get(clave);
    return typeof v === 'string' ? v : defecto;
  };
  const numero = (clave: string, defecto: number) => {
    const v = valores.get(clave);
    return typeof v === 'number' ? v : defecto;
  };

  let confirmandoModelo = $state<string | null>(null);
  let confirmandoUso = $state<string | null>(null);
  let claveDeIaEscrita = $state('');

  const proveedorDeIa = $derived(ia.proveedor);
  const pruebaDeIa = $derived(ia.prueba);
  const enviosDeIa = $derived(ia.envios);
  const reportesDeIa = $derived(ia.reportes);

  const cifra = $derived(new Intl.NumberFormat(idioma()));
  const unDecimal = $derived(new Intl.NumberFormat(idioma(), { maximumFractionDigits: 1 }));
  const nombresDeIdioma = $derived(new Intl.DisplayNames([idioma()], { type: 'language' }));
  const idiomasDe = (codigos: readonly string[]) =>
    new Intl.ListFormat(idioma(), { type: 'conjunction' }).format(
      codigos.map((c) => nombresDeIdioma.of(c) ?? c)
    );
  const megas = (bytes: number) => `${unDecimal.format(bytes / 1024 ** 2)} MB`;
  const fechaDeEnvio = $derived(
    new Intl.DateTimeFormat(idioma(), { dateStyle: 'medium', timeStyle: 'short' })
  );

  function minutosDeModelo(segundos: number): string {
    if (segundos < 60) return texto('modeloMenosDeUnMinuto');
    return `${texto('modeloUnos')} ${Math.round(segundos / 60)} ${texto('modeloMinutos')}`;
  }

  /** Lo medido: segundos por resumen en los que escriben, milisegundos por fragmento en los que leen. */
  function lecturaDeModelo(genera: boolean, valor: number): string {
    if (genera) return `${texto('modeloPrevision')} ${minutosDeModelo(valor)}.`;
    return texto('velocidadFragmentos').replace(
      '{n}',
      unDecimal.format(1000 / Math.max(valor, 0.1))
    );
  }

  function motivoDeRechazo(status: number): string {
    if (status === 401 || status === 403) return texto('iaRechazoClave');
    if (status === 404) return texto('iaRechazoModelo');
    if (status === 429) return texto('iaRechazoLimite');
    return texto('iaRechazoOtro');
  }
</script>

<Seccion titulo={texto('modelos')}>
  <p class="nb-ayuda">{texto('modelosAyuda')}</p>
  <p class="nb-ayuda">{texto('modelosAvisoDeRendimiento')}</p>

  <p class="nb-proveedor-activo" role="status">
    <strong>{texto('iaActivo')}</strong>
    {#if proveedorDeIa?.configured}
      {proveedorDeIa.model}
      {texto('iaEn')}
      <span class="nb-direccion">{proveedorDeIa.host}</span>. {texto('iaActivoSale')}
    {:else}
      {texto('iaActivoLocal')}
    {/if}
  </p>

  {#if modelos}
    <p class="nb-ayuda">
      {texto('iaCalculaEn')}
      <strong>{texto(`iaAcelerador-${modelos.accelerator}`)}</strong>.
      {#if !modelos.fastBuild}{texto('iaEdicionRapida')}{/if}
    </p>
  {/if}

  {#if modelos && !modelos.machineSupported}
    <div class="nb-aviso-indice" role="status">
      <Icon nombre="informacion" tamano={18} />
      <p class="nb-ayuda">{texto('modelosSinMaquina')}</p>
    </div>
  {/if}

  {#each modelos?.models ?? [] as modelo (modelo.id)}
    {@const avance = avanceDeModelo?.modelId === modelo.id ? avanceDeModelo : modelos?.installing}
    <article class="nb-modelo" aria-labelledby="nb-modelo-{modelo.id}">
      <header class="nb-modelo-cabecera">
        <h3 id="nb-modelo-{modelo.id}" class="nb-modelo-nombre">{modelo.name}</h3>
        <span class="nb-ayuda">{modelo.author}</span>
      </header>

      <dl class="nb-modelo-datos">
        <div>
          <dt>{texto('modeloPara')}</dt>
          <dd>{modelo.generates ? texto('modeloParaGenerar') : texto('modeloParaBuscar')}</dd>
        </div>
        {#if modelo.generates}
          <div>
            <dt>{texto('modeloComoEscribe')}</dt>
            <dd>{texto(`modeloRasgo-${modelo.traitMeasured}`)}</dd>
          </div>
          <div>
            <dt>{texto('modeloEquipo')}</dt>
            <dd>
              {texto('modeloEquipoDesde')}
              {megas(modelo.needsMemoryBytes)}
              {texto('modeloEquipoY')}
              {modelo.needsCores}
              {texto('modeloEquipoNucleos')}
            </dd>
          </div>
        {/if}
        <div>
          <dt>{texto('modeloLicencia')}</dt>
          <dd>{modelo.license}</dd>
        </div>
        <div>
          <dt>{texto('modeloDescarga')}</dt>
          <dd>{megas(modelo.diskBytes)}</dd>
        </div>
        <div>
          <dt>{texto('modeloMemoria')}</dt>
          <dd>{megas(modelo.memoryBytes)}</dd>
        </div>
        <div>
          <dt>{texto('modeloIdiomas')}</dt>
          <dd>{idiomasDe(modelo.languages)}</dd>
        </div>
      </dl>

      {#if modelo.generates && (modelo.recommended || modelo.inUse)}
        <p class="nb-ayuda" role="status">
          {modelo.inUse ? texto('modeloEnUso') : texto('modeloRecomendado')}
          {#if modelo.recommended}{texto('modeloPorQueRecomendado')}{/if}
        </p>
      {/if}

      {#if modelo.status === 'installed'}
        <PruebaDeVelocidad
          id={modelo.id}
          nombre={modelo.name}
          prueba={modelo.speed}
          lectura={(valor) => lecturaDeModelo(modelo.generates, valor)}
          {texto}
          alMedir={() => alMedirModelo?.()}
        />
      {:else if modelo.generates && modelo.estimatedSeconds !== null}
        <p class="nb-ayuda">
          {texto('modeloPrevision')}
          {minutosDeModelo(modelo.estimatedSeconds)}
          {texto('modeloPrevisionEstimada')}
        </p>
      {/if}

      {#each modelo.warnings as aviso (aviso)}
        <p class={aviso === 'EXCEEDS_MACHINE_MEMORY' ? 'nb-fallo' : 'nb-ayuda'} role="status">
          {texto(`modeloAviso-${aviso}`)}
        </p>
      {/each}

      {#if modelo.status === 'installing' && avance}
        {#if avance.done >= avance.total}
          <p class="nb-ayuda" role="status">{texto('velocidadMidiendo')}</p>
        {/if}
        <p class="nb-cobertura" role="status">
          <strong>{megas(avance.done)}</strong>
          {texto('indiceDe')}
          {megas(avance.total)}
          ({Math.floor((avance.done / Math.max(avance.total, 1)) * 100)} %)
        </p>
        <div
          class="nb-barra-cobertura"
          role="progressbar"
          aria-valuemin="0"
          aria-valuemax={avance.total}
          aria-valuenow={avance.done}
          aria-label={texto('modeloDescargando')}
        >
          <span style:width="{(avance.done / Math.max(avance.total, 1)) * 100}%"></span>
        </div>
        <div class="nb-acciones-diagnostico">
          <Button onclick={() => alCancelarModelo?.()}>{texto('modeloCancelar')}</Button>
        </div>
      {:else if modelo.status === 'installed'}
        <p class="nb-ayuda" role="status">{texto('modeloInstalado')}</p>
        <div class="nb-acciones-diagnostico">
          {#if modelo.generates && !modelo.inUse}
            {#if confirmandoUso === modelo.id}
              <p class="nb-fallo" role="alert">{texto('modeloConfirmarMemoria')}</p>
              <Button
                onclick={() => {
                  confirmandoUso = null;
                  alCambiar('ai_model_local', modelo.id);
                }}
              >
                {texto('modeloUsarIgualmente')}
              </Button>
              <Button onclick={() => (confirmandoUso = null)}>{texto('modeloNoDescargar')}</Button>
            {:else}
              <Button
                onclick={() => {
                  if (modelo.warnings.includes('EXCEEDS_MACHINE_MEMORY')) {
                    confirmandoUso = modelo.id;
                  } else {
                    alCambiar('ai_model_local', modelo.id);
                  }
                }}
              >
                {texto('modeloUsarEste')}
              </Button>
            {/if}
          {/if}
          <Button onclick={() => alQuitarModelo?.(modelo.id)}>{texto('modeloQuitar')}</Button>
        </div>
      {:else if confirmandoModelo === modelo.id}
        <div class="nb-modelo-confirmar">
          <h4 class="nb-subtitulo">{texto('modeloAntesDeDescargar')}</h4>
          <p class="nb-ayuda">
            {texto('modeloDeQuien')}
            <strong>{modelo.author}</strong>{texto('modeloBajoLicencia')}
            <strong>{modelo.license}</strong>.
          </p>
          <p class="nb-ayuda">
            {texto('modeloSeDescargaDe')} <strong>{modelo.host}</strong>. {texto('modeloQueSale')}
            {modelo.whatIsSent}.
          </p>
          {#if modelo.warnings.includes('EXCEEDS_MACHINE_MEMORY')}
            <p class="nb-fallo" role="alert">{texto('modeloConfirmarMemoria')}</p>
          {/if}
          {#if modelo.fits === false}
            <p class="nb-fallo" role="alert">
              {texto('modeloNoCabe')}
              {megas(modelo.diskBytes)}{texto('modeloNoCabeLibres')}
              {megas(modelo.freeBytes ?? 0)}.
            </p>
          {/if}
          <div class="nb-acciones-diagnostico">
            {#if modelo.fits !== false}
              <Button
                onclick={() => {
                  confirmandoModelo = null;
                  alDescargarModelo?.(modelo.id, modelo.host);
                }}
              >
                {texto('modeloAutorizarYDescargar')}
              </Button>
            {/if}
            <Button onclick={() => (confirmandoModelo = null)}>{texto('modeloNoDescargar')}</Button>
          </div>
        </div>
      {:else}
        {#if modelo.status === 'broken'}
          <p class="nb-ayuda" role="status">{texto('modeloRoto')}</p>
        {/if}
        <div class="nb-acciones-diagnostico">
          <Button onclick={() => (confirmandoModelo = modelo.id)}>
            {modelo.status === 'broken' ? texto('modeloReinstalar') : texto('modeloDescargar')}
          </Button>
        </div>
      {/if}

      <AvisosDeDescarga
        pide={modeloPideAutorizar}
        fallo={falloDeModelo}
        queSale={modelo.whatIsSent}
        {texto}
        alAutorizar={alAutorizarModelo}
      />

      {#if modelo.exceedsMemoryLimit}
        <p class="nb-ayuda" role="status">
          {texto('modeloNoCabeEnElTope')}
          {megas(modelo.memoryBytes)}.
        </p>
        {#if modelo.suggestedLimitMb !== null}
          <div class="nb-acciones-diagnostico">
            <Button
              onclick={() => {
                alCambiar('ai_memory_limit_mb', modelo.suggestedLimitMb ?? 0);
                if (modelo.generates && modelo.status === 'installed') {
                  alCambiar('ai_model_local', modelo.id);
                }
              }}
            >
              {texto('modeloSubirTope')}
              {megas((modelo.suggestedLimitMb ?? 0) * 1024 ** 2)}
            </Button>
          </div>
        {/if}
      {/if}
    </article>
  {/each}

  {#if modelos}
    <h3 class="nb-subtitulo">{texto('modelosRecursos')}</h3>
    <p class="nb-ayuda">{texto('modelosRecursosAyuda')}</p>

    {#if modelos.backgroundPause}
      <div class="nb-aviso-indice" role="status">
        <Icon nombre="informacion" tamano={18} />
        <p class="nb-ayuda">
          {texto(
            modelos.backgroundPause === 'AI_SUSPENDED_HEAT'
              ? 'modelosEnPausaCalor'
              : 'modelosEnPausaBateria'
          )}
        </p>
      </div>
    {/if}

    <Field etiqueta={texto('modelosHilos')} descripcion={texto('modelosHilosAyuda')}>
      {#snippet children({ id, 'aria-describedby': describedby })}
        <div
          class="nb-topes"
          role="radiogroup"
          {id}
          aria-label={texto('modelosHilos')}
          aria-describedby={describedby}
        >
          {#each hilosOfrecidos(modelos.cores) as hilos (hilos)}
            <button
              type="button"
              role="radio"
              class="nb-tope"
              aria-checked={numero('ai_threads', 0) === hilos}
              onclick={() => alCambiar('ai_threads', hilos)}
            >
              {hilos === 0 ? texto('modelosHilosAutomatico') : hilos}
              <span class="nb-tope-detalle">
                {hilos === 0
                  ? `${modelos.automaticThreads} ${texto('modelosDe')} ${modelos.cores}`
                  : `${texto('modelosDe')} ${modelos.cores}`}
              </span>
            </button>
          {/each}
        </div>
      {/snippet}
    </Field>

    <Field etiqueta={texto('modelosMemoriaTope')} descripcion={texto('modelosMemoriaAyuda')}>
      {#snippet children({ id, 'aria-describedby': describedby })}
        <div
          class="nb-topes"
          role="radiogroup"
          {id}
          aria-label={texto('modelosMemoriaTope')}
          aria-describedby={describedby}
        >
          {#each MEMORIAS_DE_IA as memoria (memoria)}
            <button
              type="button"
              role="radio"
              class="nb-tope"
              aria-checked={numero('ai_memory_limit_mb', 1024) === memoria}
              onclick={() => alCambiar('ai_memory_limit_mb', memoria)}
            >
              {memoria < 1024 ? `${memoria} MB` : `${memoria / 1024} GB`}
            </button>
          {/each}
        </div>
      {/snippet}
    </Field>
  {/if}

  <h3 class="nb-subtitulo">{texto('iaGenerador')}</h3>
  <p class="nb-ayuda">{texto('iaGeneradorAyuda')}</p>
  <div class="nb-topes" role="radiogroup" aria-label={texto('iaGenerador')}>
    {#each GENERADORES_DE_IA as generador (generador)}
      <button
        type="button"
        role="radio"
        class="nb-tope"
        aria-checked={cadena('ai_generator', 'local') === generador}
        onclick={() => alCambiar('ai_generator', generador)}
      >
        {texto(`iaGenerador-${generador}`)}
      </button>
    {/each}
  </div>

  <h3 class="nb-subtitulo">{texto('iaExterna')}</h3>
  <p class="nb-ayuda">{texto('iaExternaAyuda')}</p>

  <Field etiqueta={texto('iaProtocolo')}>
    {#snippet children({ id })}
      <div class="nb-topes" role="radiogroup" {id} aria-label={texto('iaProtocolo')}>
        {#each PROTOCOLOS_DE_IA as protocolo (protocolo)}
          <button
            type="button"
            role="radio"
            class="nb-tope"
            aria-checked={cadena('ai_provider', 'none') === protocolo}
            onclick={() => alCambiar('ai_provider', protocolo)}
          >
            {texto(`iaProtocolo-${protocolo}`)}
          </button>
        {/each}
      </div>
    {/snippet}
  </Field>

  {#if cadena('ai_provider', 'none') !== 'none'}
    <Field etiqueta={texto('iaServidor')}>
      {#snippet children({ id })}
        <input
          {id}
          class="nb-entrada"
          type="text"
          inputmode="url"
          autocomplete="off"
          spellcheck="false"
          placeholder={cadena('ai_provider', 'none') === 'anthropic'
            ? 'api.anthropic.com'
            : texto('iaServidorEjemplo')}
          value={cadena('ai_host', '')}
          onchange={(evento) => alCambiar('ai_host', evento.currentTarget.value.trim())}
        />
      {/snippet}
    </Field>
    {#if proveedorDeIa?.invalidAddress}
      <p class="nb-fallo" role="alert">{texto('iaDireccionNoVale')}</p>
    {:else if proveedorDeIa?.endpoint}
      <p class="nb-ayuda" role="status">
        {texto('vozSeEnviaA')}
        <span class="nb-selectable nb-direccion">{proveedorDeIa.endpoint}</span>
      </p>
    {/if}

    <Field etiqueta={texto('iaModelo')}>
      {#snippet children({ id })}
        <input
          {id}
          class="nb-entrada"
          type="text"
          autocomplete="off"
          spellcheck="false"
          value={cadena('ai_model', '')}
          onchange={(evento) => alCambiar('ai_model', evento.currentTarget.value.trim())}
        />
      {/snippet}
    </Field>

    {#if proveedorDeIa?.host}
      {#if !proveedorDeIa.keyringAvailable}
        <p class="nb-ayuda">{texto('vozSinLlaveroAyuda')}</p>
      {:else}
        <Field etiqueta={texto('iaClave')}>
          {#snippet children({ id })}
            <input
              {id}
              class="nb-entrada"
              type="password"
              autocomplete="off"
              spellcheck="false"
              bind:value={claveDeIaEscrita}
            />
          {/snippet}
        </Field>
        <p class="nb-ayuda">{texto('iaClaveAyuda')}</p>
        <div class="nb-fila">
          <span class="nb-fila-texto">
            {#if proveedorDeIa.credentialStored}{texto('vozClaveGuardada')}{/if}
          </span>
          {#if proveedorDeIa.credentialStored}
            <Button onclick={() => alIa?.('borrarClave')}>{texto('vozClaveBorrar')}</Button>
          {/if}
          <Button
            onclick={() => {
              alIa?.('guardarClave', claveDeIaEscrita);
              claveDeIaEscrita = '';
            }}
          >
            {texto('vozClaveGuardar')}
          </Button>
        </div>
      {/if}
    {/if}

    {#if proveedorDeIa?.configured}
      <div class="nb-acciones-diagnostico">
        <Button deshabilitado={ia.probando} onclick={() => alIa?.('probar')}>
          {texto('iaProbar')}
        </Button>
      </div>
    {/if}

    {#if pruebaDeIa?.outcome === 'needsConsent'}
      <div class="nb-modelo-confirmar" role="region" aria-label={texto('iaAntesDelPrimerEnvio')}>
        <h4 class="nb-subtitulo">{texto('iaAntesDelPrimerEnvio')}</h4>
        <p class="nb-ayuda">
          {texto('iaSeEnviaraA')} <strong>{pruebaDeIa.host}</strong>. {texto('modeloQueSale')}
          {pruebaDeIa.whatIsSent}.
        </p>
        <p class="nb-ayuda" data-testid="ia-tamano-envio-prueba">
          {texto('iaTamanoDelEnvio')
            .replace('{caracteres}', String(pruebaDeIa.body.length))
            .replace('{tokens}', String(Math.ceil(pruebaDeIa.body.length / 4)))}
        </p>
        <p class="nb-ayuda">{texto('iaRetencion')}</p>
        <pre class="nb-cuerpo-de-envio nb-selectable">{pruebaDeIa.body}</pre>
        <div class="nb-acciones-diagnostico">
          <Button onclick={() => alIa?.('autorizarYProbar')}>{texto('iaAutorizarYEnviar')}</Button>
          <Button onclick={() => alIa?.('descartarPrueba')}>{texto('modeloNoDescargar')}</Button>
        </div>
      </div>
    {:else if pruebaDeIa?.outcome === 'answered'}
      <p class="nb-ayuda" role="status">
        {texto('iaRespondio')} <span class="nb-selectable">{pruebaDeIa.text}</span>
      </p>
    {:else if pruebaDeIa?.outcome === 'rejected'}
      <p class="nb-fallo" role="alert">
        {texto('iaRechazo')}
        {pruebaDeIa.status}. {motivoDeRechazo(pruebaDeIa.status)}
      </p>
    {:else if pruebaDeIa?.outcome === 'notConfigured'}
      <p class="nb-fallo" role="alert">{texto('iaSinConfigurar')}</p>
    {/if}
  {/if}

  <h3 class="nb-subtitulo">{texto('iaEnvios')}</h3>
  <p class="nb-ayuda">{texto('iaEnviosAyuda')}</p>
  {#if enviosDeIa.length === 0}
    <p class="nb-ayuda">{texto('iaSinEnvios')}</p>
  {:else}
    <ul class="nb-envios">
      {#each enviosDeIa as envio (envio.id)}
        <li>
          <details class="nb-envio">
            <summary>
              {fechaDeEnvio.format(new Date(envio.sentAt))} · {envio.model}
              {texto('iaEn')}
              {envio.host} · {cifra.format(envio.bytes)} B · {envio.status === null
                ? texto('iaSinRespuesta')
                : envio.status}
            </summary>
            <pre class="nb-cuerpo-de-envio nb-selectable">{envio.body}</pre>
          </details>
        </li>
      {/each}
    </ul>
    <div class="nb-acciones-diagnostico">
      <Button onclick={() => alIa?.('borrarEnvios')}>{texto('iaBorrarEnvios')}</Button>
    </div>
  {/if}

  <h3 class="nb-subtitulo">{texto('iaReportes')}</h3>
  <p class="nb-ayuda">{texto('iaReportesAyuda')}</p>
  {#if reportesDeIa.length === 0}
    <p class="nb-ayuda">{texto('iaSinReportes')}</p>
  {:else}
    <ul class="nb-envios">
      {#each reportesDeIa as reporte (reporte.id)}
        <li>
          <details class="nb-envio">
            <summary>
              {fechaDeEnvio.format(new Date(reporte.createdAt))} · {reporte.function} · {texto(
                `iaMotivo-${reporte.reason}`
              )}
            </summary>
            <p class="nb-ayuda">
              {reporte.templateId}@{reporte.templateVersion} · {reporte.providerLabel}
            </p>
            {#if reporte.note}
              <p class="nb-ayuda nb-selectable">{reporte.note}</p>
            {/if}
            <pre class="nb-cuerpo-de-envio nb-selectable">{reporte.output}</pre>
            <div class="nb-acciones-diagnostico">
              <Button onclick={() => alQuitarReporte?.(reporte.id)}>
                {texto('iaQuitarReporte')}
              </Button>
            </div>
          </details>
        </li>
      {/each}
    </ul>
    <div class="nb-acciones-diagnostico">
      <Button onclick={() => alIa?.('exportarReportes')}>{texto('iaExportarReportes')}</Button>
      <Button onclick={() => alIa?.('borrarReportes')}>{texto('iaBorrarReportes')}</Button>
    </div>
  {/if}
</Seccion>
