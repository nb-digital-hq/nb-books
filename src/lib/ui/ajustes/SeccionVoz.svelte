<!--
  @component
  Sección de Voz de Ajustes: selección de origen (local, neuronal, servidor),
  gestión del modelo de voz neuronal y credenciales del servicio de síntesis.
-->
<script lang="ts">
  import type {
    AiInstallProgress,
    CredentialStatus,
    NetworkReport,
    NeuralVoice,
    SettingValue
  } from '$lib/bindings';
  import { rutaDeImagen, synthesizeSpeech } from '$core/ipc';
  import { idioma } from '$lib/i18n';
  import { mensajeDeError } from '$lib/i18n/errores';
  import type { VozDisponible } from '$lib/voz/contrato';
  import { fraseDeMuestra, MuestraDeVoz } from '$lib/voz/muestra.svelte';

  import Button from '../Button.svelte';
  import Field from '../Field.svelte';
  import Spinner from '../Spinner.svelte';
  import Seccion from '../vistas/Seccion.svelte';
  import BotonOir from './BotonOir.svelte';
  import AvisosDeDescarga from './AvisosDeDescarga.svelte';
  import PruebaDeVelocidad from './PruebaDeVelocidad.svelte';
  import VocesParaElegir from './VocesParaElegir.svelte';
  import { anfitrionDe, lecturaDeVoz, ORIGENES_DE_VOZ } from './tipos';

  interface Props {
    valores: ReadonlyMap<string, SettingValue>;
    texto: (clave: string) => string;
    alCambiar: (clave: string, valor: SettingValue) => unknown;
    /** Se va a oír una voz: lo que estuviera leyendo se calla. */
    alOir?: () => void;
    red?: NetworkReport | null;
    credencial?: CredentialStatus | null;
    puntoDeVoz?: string | null;
    avanceDeModelo?: AiInstallProgress | null;
    modeloPideAutorizar?: string | null;
    falloDeModelo?: string | null;
    /** Qué se envía al descargar un modelo, dicho por el runtime. */
    queSale?: string;
    alAutorizarModelo?: (host: string) => void;
    alAutorizarVoz?: () => void;
    alGuardarCredencial?: (secreto: string) => void;
    alBorrarCredencial?: () => void;
    alDescargarModelo?: (id: string, host: string) => void;
    alCancelarModelo?: () => void;
    alQuitarModelo?: (id: string) => void;
  }

  let {
    valores,
    texto,
    alCambiar,
    alOir,
    red = null,
    credencial = null,
    puntoDeVoz = null,
    avanceDeModelo = null,
    modeloPideAutorizar = null,
    falloDeModelo = null,
    queSale = '',
    alAutorizarModelo,
    alAutorizarVoz,
    alGuardarCredencial,
    alBorrarCredencial,
    alDescargarModelo,
    alCancelarModelo,
    alQuitarModelo
  }: Props = $props();

  const cadena = (clave: string, defecto: string) => {
    const v = valores.get(clave);
    return typeof v === 'string' ? v : defecto;
  };

  const origen = $derived(cadena('voice_provider', 'local'));

  const muestra = new MuestraDeVoz(() => alOir?.());
  // Se calla al salir de aquí, y también al cambiar de origen.
  $effect(() => {
    void origen;
    return () => muestra.parar();
  });

  let vozNeuronal = $state<NeuralVoice | null>(null);
  let falloAlOir = $state<string | null>(null);
  const vocesDeKokoro = $derived(
    (vozNeuronal?.voices ?? []).map((v) => ({ id: v.id, nombre: v.name, idioma: v.language }))
  );
  // La grabación incluida, hecha con este mismo motor: se oye al instante y antes de descargar.
  const tocarKokoro = (voz: VozDisponible) =>
    muestra.tocar(voz.id, async () => `/muestras/${voz.id}.opus`);
  function oirServicio() {
    falloAlOir = null;
    muestra
      .alternar('servicio', async () => {
        return rutaDeImagen(await synthesizeSpeech(fraseDeMuestra(idioma()), 1));
      })
      .catch((e: unknown) => {
        falloAlOir = e instanceof Error ? texto('vozNoSuena') : mensajeDeError(e);
      });
  }

  let cargandoVoz = $state(false);
  let confirmandoModelo = $state<string | null>(null);
  let claveEscrita = $state('');

  const unDecimal = $derived(new Intl.NumberFormat(idioma(), { maximumFractionDigits: 1 }));
  const megas = (bytes: number) => `${unDecimal.format(bytes / 1024 ** 2)} MB`;

  async function preguntar() {
    cargandoVoz = true;
    try {
      const { neuralVoice } = await import('$core/ipc/voz');
      vozNeuronal = await neuralVoice();
    } catch {
      vozNeuronal = null;
    } finally {
      cargandoVoz = false;
    }
  }

  $effect(() => {
    // Al acabar una descarga se vuelve a preguntar: ya está instalada y medida.
    void avanceDeModelo?.modelId;
    if (origen !== 'neural') return;
    void preguntar();
  });

  const vozEnClaroPorLaRed = $derived.by(() => {
    const escrito = (puntoDeVoz ?? cadena('speech_host', '')).trim();
    if (!escrito.startsWith('http://')) return false;

    const autoridad = escrito.slice('http://'.length).split(/[/?#]/)[0] ?? '';
    const anfitrion = autoridad.split('@').pop() ?? '';
    const host = (
      anfitrion.startsWith('[')
        ? anfitrion.slice(1, anfitrion.indexOf(']'))
        : (anfitrion.split(':')[0] ?? '')
    ).toLowerCase();
    if (host === 'localhost' || host.startsWith('127.') || host === '::1') return false;
    return host.length > 0;
  });

  const vozAutorizada = $derived(
    (red?.consents ?? []).some(
      (permiso) =>
        permiso.purpose === 'speech' && permiso.host === anfitrionDe(cadena('speech_host', ''))
    )
  );
</script>

<Seccion titulo={texto('voz')}>
  <h3 class="nb-subtitulo">{texto('vozOrigen')}</h3>
  <p class="nb-ayuda">{texto('vozOrigenAyuda')}</p>
  <div class="nb-topes" role="radiogroup" aria-label={texto('vozOrigen')}>
    {#each ORIGENES_DE_VOZ as cual (cual)}
      <button
        type="button"
        role="radio"
        class="nb-tope"
        aria-checked={origen === cual}
        onclick={() => alCambiar('voice_provider', cual)}
      >
        {texto(`vozOrigen-${cual}`)}
      </button>
    {/each}
  </div>
  <p class="nb-ayuda" role="status">{texto(`vozOrigenAyuda-${origen}`)}</p>

  {#if origen === 'announcer' || origen === 'neural'}
    <AvisosDeDescarga
      pide={modeloPideAutorizar}
      fallo={falloDeModelo}
      {queSale}
      {texto}
      alAutorizar={alAutorizarModelo}
    />
  {/if}

  {#if origen === 'local'}
    {#await import('./VozDeEsteSistema.svelte') then { default: VozDeEsteSistema }}
      <VozDeEsteSistema
        elegida={cadena('voice_name', '')}
        {muestra}
        {texto}
        alElegir={(id) => void alCambiar('voice_name', id)}
      />
    {/await}
  {/if}

  {#if origen === 'announcer'}
    {#await import('./LocutoresDeVoz.svelte') then { default: LocutoresDeVoz }}
      <LocutoresDeVoz
        {texto}
        estilo={cadena('announcer_style', '')}
        elegidos={cadena('announcer_voices', '')}
        avance={avanceDeModelo}
        {muestra}
        {alCambiar}
        alDescargar={alDescargarModelo}
        alCancelar={alCancelarModelo}
        alQuitar={alQuitarModelo}
      />
    {/await}
  {/if}

  {#if origen === 'neural' && cargandoVoz && !vozNeuronal}
    <p class="nb-ayuda" role="status">
      <Spinner etiqueta={texto('vozCargando')} enLinea />
      {texto('vozCargando')}
    </p>
  {/if}

  {#if origen === 'neural' && vozNeuronal}
    {@const voz = vozNeuronal}
    <article class="nb-modelo" aria-labelledby="nb-voz-neuronal">
      <header class="nb-modelo-cabecera">
        <h3 id="nb-voz-neuronal" class="nb-modelo-nombre">{voz.name}</h3>
        <span class="nb-ayuda">{voz.author}</span>
      </header>

      {#if voz.installed}
        {#if voz.ready}
          <p class="nb-ayuda" role="status">{texto('vozListaParaNarrar')}</p>
        {:else}
          <p class="nb-ayuda" role="status">
            {texto(`vozMotivo-${voz.reason ?? 'NO_SE_CARGA'}`)}
          </p>
        {/if}
      {/if}
      <VocesParaElegir
        voces={vocesDeKokoro}
        elegida={cadena('voice_name', '')}
        {muestra}
        tocar={tocarKokoro}
        {texto}
        alElegir={(id) => void alCambiar('voice_name', id)}
      />
      {#if voz.installed}
        <h4 class="nb-subtitulo">{texto('velocidadEnEsteEquipo')}</h4>
        <p class="nb-ayuda">{texto('velocidadNoSuena')}</p>
        <PruebaDeVelocidad
          id={voz.id}
          nombre={voz.name}
          prueba={voz.speed}
          lectura={(valor) => `${voz.name}: ${lecturaDeVoz(valor, texto, idioma())}`}
          {texto}
          alMedir={() => void preguntar()}
        />
      {/if}

      <dl class="nb-modelo-datos">
        <div>
          <dt>{texto('modeloLicencia')}</dt>
          <dd>{voz.licence}</dd>
        </div>
        <div>
          <dt>{texto('modeloDescarga')}</dt>
          <dd>{megas(voz.downloadBytes)}</dd>
        </div>
        <div>
          <dt>{texto('modeloMemoria')}</dt>
          <dd>{megas(voz.memoryBytes)}</dd>
        </div>
      </dl>

      {#if voz.installed}
        <div class="nb-acciones-diagnostico">
          <Button onclick={() => alQuitarModelo?.(voz.id)}>
            {texto('modeloQuitar')}
          </Button>
        </div>
      {:else if avanceDeModelo?.modelId === voz.id}
        <p class="nb-cobertura" role="status">
          <strong>{megas(avanceDeModelo.done)}</strong>
          {texto('indiceDe')}
          {megas(avanceDeModelo.total)}
        </p>
        <div class="nb-acciones-diagnostico">
          <Button onclick={() => alCancelarModelo?.()}>{texto('modeloCancelar')}</Button>
        </div>
      {:else if confirmandoModelo === voz.id}
        <div class="nb-modelo-confirmar">
          <h4 class="nb-subtitulo">{texto('modeloAntesDeDescargar')}</h4>
          <p class="nb-ayuda">
            {texto('modeloDeQuien')}
            <strong>{voz.author}</strong>{texto('modeloBajoLicencia')}
            <strong>{voz.licence}</strong>.
          </p>
          <p class="nb-ayuda">
            {texto('modeloSeDescargaDe')} <strong>{voz.host}</strong>. {texto('vozQueNoSale')}
          </p>
          <div class="nb-acciones-diagnostico">
            <Button
              onclick={() => {
                confirmandoModelo = null;
                alDescargarModelo?.(voz.id, voz.host);
              }}
            >
              {texto('modeloAutorizarYDescargar')}
            </Button>
            <Button onclick={() => (confirmandoModelo = null)}>
              {texto('modeloNoDescargar')}
            </Button>
          </div>
        </div>
      {:else}
        <p class="nb-ayuda">{texto('vozNoInstalada')}</p>
        <div class="nb-acciones-diagnostico">
          <Button onclick={() => (confirmandoModelo = voz.id)}>
            {texto('modeloDescargar')}
          </Button>
        </div>
      {/if}
    </article>
  {/if}

  {#if origen === 'remote'}
    <Field etiqueta={texto('vozServidor')}>
      {#snippet children({ id })}
        <input
          {id}
          class="nb-entrada"
          type="text"
          inputmode="url"
          autocomplete="off"
          spellcheck="false"
          placeholder={texto('vozServidorEjemplo')}
          value={cadena('speech_host', '')}
          onchange={(evento) => alCambiar('speech_host', evento.currentTarget.value.trim())}
        />
      {/snippet}
    </Field>
    <p class="nb-ayuda">{texto('vozServidorAyuda')}</p>
    {#if puntoDeVoz}
      <p class="nb-ayuda" role="status">
        {texto('vozSeEnviaA')} <span class="nb-selectable nb-direccion">{puntoDeVoz}</span>
      </p>
    {/if}
    {#if vozEnClaroPorLaRed}
      <div class="nb-fila">
        <span class="nb-fila-texto">
          {texto('vozEnClaro')}
          <span class="nb-ayuda">{texto('vozEnClaroAyuda')}</span>
        </span>
      </div>
    {/if}

    <Field etiqueta={texto('vozModelo')}>
      {#snippet children({ id })}
        <input
          {id}
          class="nb-entrada"
          type="text"
          autocomplete="off"
          spellcheck="false"
          value={cadena('speech_model', '')}
          onchange={(evento) => alCambiar('speech_model', evento.currentTarget.value.trim())}
        />
      {/snippet}
    </Field>

    <Field etiqueta={texto('vozNombre')}>
      {#snippet children({ id })}
        <input
          {id}
          class="nb-entrada"
          type="text"
          autocomplete="off"
          spellcheck="false"
          value={cadena('speech_voice', '')}
          onchange={(evento) => alCambiar('speech_voice', evento.currentTarget.value.trim())}
        />
      {/snippet}
    </Field>
    <p class="nb-ayuda">{texto('vozNombreAyuda')}</p>

    {#if vozAutorizada}
      {#if falloAlOir}<p class="nb-fallo" role="alert">{falloAlOir}</p>{/if}
      <div class="nb-fila">
        <span class="nb-fila-texto">
          {texto('vozProbarServicio')}
          <span class="nb-ayuda">{texto('vozProbarServicioAyuda')}</span>
        </span>
        <BotonOir
          id="servicio"
          nombre={cadena('speech_voice', '') || texto('vozOrigen-remote')}
          {muestra}
          {texto}
          onclick={oirServicio}
        />
      </div>
    {/if}

    {#if cadena('speech_host', '').trim().length > 0 && !vozAutorizada}
      <div class="nb-fila">
        <span class="nb-fila-texto">
          {texto('vozAutorizar')}
          <span class="nb-ayuda">{texto('vozAutorizarAyuda')}</span>
        </span>
        <Button onclick={() => alAutorizarVoz?.()}>{texto('autorizar')}</Button>
      </div>
    {/if}

    {#if cadena('speech_host', '').trim().length > 0}
      {#if credencial && !credencial.keyringAvailable}
        <div class="nb-fila">
          <span class="nb-fila-texto">
            {texto('vozSinLlavero')}
            <span class="nb-ayuda">{texto('vozSinLlaveroAyuda')}</span>
          </span>
        </div>
      {:else}
        <Field etiqueta={texto('vozClave')}>
          {#snippet children({ id })}
            <input
              {id}
              class="nb-entrada"
              type="password"
              autocomplete="off"
              spellcheck="false"
              placeholder={texto('vozClaveEjemplo')}
              bind:value={claveEscrita}
            />
          {/snippet}
        </Field>
        <p class="nb-ayuda">{texto('vozClaveAyuda')}</p>
        <div class="nb-fila">
          <span class="nb-fila-texto">
            {#if credencial?.stored}{texto('vozClaveGuardada')}{/if}
          </span>
          {#if credencial?.stored}
            <Button onclick={() => alBorrarCredencial?.()}>{texto('vozClaveBorrar')}</Button>
          {/if}
          <Button
            onclick={() => {
              alGuardarCredencial?.(claveEscrita);
              claveEscrita = '';
            }}
          >
            {texto('vozClaveGuardar')}
          </Button>
        </div>
      {/if}
    {/if}
  {/if}
</Seccion>
