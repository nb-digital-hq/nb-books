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
  import { idioma } from '$lib/i18n';

  import Button from '../Button.svelte';
  import Field from '../Field.svelte';
  import Spinner from '../Spinner.svelte';
  import Seccion from '../vistas/Seccion.svelte';
  import { anfitrionDe, ORIGENES_DE_VOZ } from './tipos';

  interface Props {
    valores: ReadonlyMap<string, SettingValue>;
    texto: (clave: string) => string;
    alCambiar: (clave: string, valor: SettingValue) => void;
    red?: NetworkReport | null;
    credencial?: CredentialStatus | null;
    puntoDeVoz?: string | null;
    avanceDeModelo?: AiInstallProgress | null;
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
    red = null,
    credencial = null,
    puntoDeVoz = null,
    avanceDeModelo = null,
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

  let vozNeuronal = $state<NeuralVoice | null>(null);
  let cargandoVoz = $state(false);
  let confirmandoModelo = $state<string | null>(null);
  let claveEscrita = $state('');

  const unDecimal = $derived(new Intl.NumberFormat(idioma(), { maximumFractionDigits: 1 }));
  const megas = (bytes: number) => `${unDecimal.format(bytes / 1024 ** 2)} MB`;

  $effect(() => {
    if (cadena('voice_provider', 'local') !== 'neural') return;
    cargandoVoz = true;
    void import('$core/ipc/voz')
      .then(({ neuralVoice }) => neuralVoice(true))
      .then((vista) => {
        vozNeuronal = vista;
      })
      .catch(() => {
        vozNeuronal = null;
      })
      .finally(() => {
        cargandoVoz = false;
      });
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
    {#each ORIGENES_DE_VOZ as origen (origen)}
      <button
        type="button"
        role="radio"
        class="nb-tope"
        aria-checked={cadena('voice_provider', 'local') === origen}
        onclick={() => alCambiar('voice_provider', origen)}
      >
        {texto(`vozOrigen-${origen}`)}
      </button>
    {/each}
  </div>

  {#if cadena('voice_provider', 'local') === 'neural' && cargandoVoz && !vozNeuronal}
    <p class="nb-ayuda" role="status">
      <Spinner etiqueta={texto('vozCargando')} enLinea />
      {texto('vozCargando')}
    </p>
  {/if}

  {#if cadena('voice_provider', 'local') === 'neural' && vozNeuronal}
    {@const voz = vozNeuronal}
    <article class="nb-modelo" aria-labelledby="nb-voz-neuronal">
      <header class="nb-modelo-cabecera">
        <h3 id="nb-voz-neuronal" class="nb-modelo-nombre">{voz.name}</h3>
        <span class="nb-ayuda">{voz.author}</span>
      </header>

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
        <div>
          <dt>{texto('vozVoces')}</dt>
          <dd>{voz.voices.map((v) => v.name).join(', ')}</dd>
        </div>
      </dl>

      {#if voz.factor !== null}
        <p class="nb-ayuda" role="status">
          {texto('vozFactor')}
          {unDecimal.format(voz.factor)}
        </p>
      {/if}

      {#if voz.installed}
        {#if voz.ready}
          <p class="nb-ayuda" role="status">{texto('vozListaParaNarrar')}</p>
        {:else}
          <p class="nb-ayuda" role="status">
            {texto(`vozMotivo-${voz.reason ?? 'NO_SE_CARGA'}`)}
          </p>
        {/if}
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

  {#if cadena('voice_provider', 'local') === 'remote'}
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
