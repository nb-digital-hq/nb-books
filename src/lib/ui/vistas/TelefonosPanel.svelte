<!--
  @component
  Dispositivos / Tus teléfonos para NB Books Mobile (ADR-016), alineado con
  el patrón visual de NB Sound: una sola tarjeta unificada con interruptor, lista
  de teléfonos conectados y diálogo modal de emparejamiento QR.
-->
<script lang="ts">
  import { untrack } from 'svelte';
  import { NbError, onDomainEvent } from '$core/ipc';
  import {
    mobileDevices,
    mobileFirewall,
    mobileFirewallAllow,
    mobilePair,
    mobileReleaseControl,
    mobileRevoke,
    mobileSetEnabled,
    mobileState
  } from '$core/ipc/movil';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_AJUSTES } from '$lib/i18n/locales/ajustes';
  import type {
    FirewallStatus,
    MobileDevice,
    MobilePairing,
    MobileServerState
  } from '$lib/bindings';
  import Button from '../Button.svelte';
  import Dialogo from '../Dialogo.svelte';
  import Icon from '../Icon.svelte';
  import Switch from '../Switch.svelte';

  interface Props {
    /** Los textos de Ajustes en el idioma activo. */
    texto?: (clave: string) => string;
  }

  let { texto: textoProp }: Props = $props();

  const diccionario = $derived(TEXTOS_DE_AJUSTES[idioma()] as Record<string, string>);
  const texto = (clave: string): string =>
    textoProp ? textoProp(clave) : (diccionario[clave] ?? clave);

  let servidor = $state<MobileServerState>({ activo: false, direccion: null });
  let telefonos = $state<MobileDevice[]>([]);
  let emparejar = $state<MobilePairing | null>(null);
  let dialogoAbierto = $state(false);
  let resta = $state(0);
  let emparejado = $state<string | null>(null);
  let quitando = $state<MobileDevice | null>(null);
  let antes = new Set<string>();
  let aviso = $state<string | null>(null);
  let ocupado = $state(false);
  /** Lo que dice el cortafuegos del sistema; solo se mira con el servidor encendido. */
  let cortafuegos = $state<FirewallStatus | null>(null);
  let pidiendoCortafuegos = $state(false);
  const bloqueado = $derived(servidor.activo && cortafuegos?.telefono === 'bloqueado');

  async function comprobarCortafuegos() {
    if (!servidor.activo) {
      cortafuegos = null;
      return;
    }
    cortafuegos = await mobileFirewall().catch(() => cortafuegos);
  }

  async function permitirCortafuegos() {
    if (pidiendoCortafuegos) return;
    pidiendoCortafuegos = true;
    try {
      cortafuegos = await mobileFirewallAllow().catch(() => cortafuegos);
    } finally {
      pidiendoCortafuegos = false;
    }
  }

  const fecha = $derived(
    new Intl.DateTimeFormat(idioma(), { dateStyle: 'medium', timeStyle: 'short' })
  );

  function explicar(error: unknown): string {
    const codigo = error instanceof NbError ? error.code : '';
    return codigo === 'COMPONENT_UNAVAILABLE' ? texto('movilSinPuerto') : String(codigo);
  }

  async function releer() {
    try {
      [servidor, telefonos] = await Promise.all([mobileState(), mobileDevices()]);
      void comprobarCortafuegos();
      if (!servidor.activo) emparejar = null;
      if (dialogoAbierto && !emparejado) {
        const nuevo = telefonos.find((x) => !antes.has(x.id));
        if (nuevo) {
          emparejado = nuevo.nombre;
          emparejar = null;
        }
      }
    } catch (error) {
      aviso = explicar(error);
    }
  }

  $effect(() => {
    untrack(() => {
      void releer();
    });
    const bajas = [
      onDomainEvent('MobileDevicesChanged', () => void releer()),
      onDomainEvent('RemoteControllerChanged', () => void releer())
    ];
    return () => {
      for (const baja of bajas) void baja.then((f) => f());
    };
  });

  // Cuenta atrás activa solo mientras el diálogo QR está abierto.
  $effect(() => {
    if (!dialogoAbierto || !emparejar) return;
    const plazo = setInterval(() => (resta = Math.max(0, resta - 1)), 1000);
    return () => clearInterval(plazo);
  });

  // Cierre automático breve tras emparejar correctamente.
  $effect(() => {
    if (!dialogoAbierto || !emparejado) return;
    const cierre = setTimeout(() => cerrarDialogo(), 2500);
    return () => clearTimeout(cierre);
  });

  function tiempoRestante(segundos: number): string {
    const min = Math.floor(segundos / 60);
    const seg = String(segundos % 60).padStart(2, '0');
    return `${min}:${seg}`;
  }

  async function encender(activo: boolean) {
    ocupado = true;
    aviso = null;
    try {
      servidor = await mobileSetEnabled(activo);
      if (!activo) emparejar = null;
      await comprobarCortafuegos();
      // Al encender, si está bloqueado y se puede, se pide una vez al sistema.
      if (bloqueado && cortafuegos?.sePuedePedir) await permitirCortafuegos();
    } catch (error) {
      aviso = explicar(error);
    } finally {
      ocupado = false;
    }
  }

  async function abrirConectar() {
    dialogoAbierto = true;
    await pedirCodigo();
  }

  function cerrarDialogo() {
    dialogoAbierto = false;
    emparejar = null;
    emparejado = null;
  }

  async function pedirCodigo() {
    ocupado = true;
    aviso = null;
    emparejado = null;
    antes = new Set(telefonos.map((t) => t.id));
    try {
      emparejar = await mobilePair();
      resta = emparejar.segundos;
      servidor = await mobileState();
    } catch (error) {
      emparejar = null;
      aviso = explicar(error);
    } finally {
      ocupado = false;
    }
  }

  async function revocarConfirmado() {
    if (!quitando) return;
    const { id } = quitando;
    quitando = null;
    try {
      await mobileRevoke(id);
    } catch (error) {
      aviso = explicar(error);
    }
    await releer();
  }
</script>

<div class="nb-dispositivos">
  <section class="nb-disp-tarjeta" aria-labelledby="nb-telefonos-titulo">
    <h3 id="nb-telefonos-titulo" class="nb-disp-titulo">
      <Icon nombre="telefono" tamano={20} />
      <span>{texto('movilTelefonos')}</span>
    </h3>

    <div class="nb-fila-cab">
      <div class="nb-fila-texto">
        <strong>{texto('movilServidor')}</strong>
        <span class="nb-ayuda" role="status">
          {texto('movilAyuda')}
          {#if servidor.activo && servidor.direccion}
            {texto('movilEscuchando').replace('{direccion}', servidor.direccion)}
          {:else}
            {texto('movilApagado')}
          {/if}
        </span>
      </div>
      <Switch
        etiqueta={texto('movilServidor')}
        activo={servidor.activo}
        deshabilitado={ocupado}
        alCambiar={(v) => void encender(v)}
      />
    </div>

    {#if bloqueado}
      <div class="nb-cortafuegos" role="alert">
        <p class="nb-fallo">{texto('movilCortafuegos')}</p>
        {#if cortafuegos?.sePuedePedir}
          <Button
            variante="contorno"
            onclick={() => void permitirCortafuegos()}
            deshabilitado={pidiendoCortafuegos}
          >
            {pidiendoCortafuegos
              ? texto('movilCortafuegosPidiendo')
              : texto('movilCortafuegosPermitir')}
          </Button>
        {/if}
      </div>
    {/if}

    {#if aviso}
      <p class="nb-fallo" role="alert">{aviso}</p>
    {/if}

    {#if telefonos.length === 0}
      <p class="nb-ayuda">{texto('movilSinTelefonos')}</p>
    {:else}
      <ul class="nb-telefonos">
        {#each telefonos as telefono (telefono.id)}
          <li class="nb-tel-fila">
            <span class="nb-tel-icono" aria-hidden="true">
              <Icon nombre="telefono" tamano={22} />
            </span>
            <span class="nb-tel-datos">
              <strong>{telefono.nombre}</strong>
              <small class:vivo={telefono.controlando}>
                {#if telefono.controlando}
                  {texto('movilControlando')}
                {:else if telefono.vistoEn}
                  {texto('movilVisto').replace('{fecha}', fecha.format(new Date(telefono.vistoEn)))}
                {:else}
                  {texto('movilNuncaVisto')}
                {/if}
              </small>
            </span>
            <div class="nb-tel-acciones">
              {#if telefono.controlando}
                <Button variante="contorno" onclick={() => void mobileReleaseControl()}>
                  {texto('movilCortar')}
                </Button>
              {/if}
              <Button variante="contorno" onclick={() => (quitando = telefono)}>
                {texto('quitar')}
              </Button>
            </div>
          </li>
        {/each}
      </ul>
    {/if}

    <div class="nb-acciones">
      <Button variante="primario" onclick={() => void abrirConectar()} deshabilitado={ocupado}>
        <Icon nombre="mas" tamano={18} />
        {texto('movilEmparejar')}
      </Button>
    </div>
  </section>
</div>

<Dialogo
  titulo={texto('movilEmparejar')}
  abierto={dialogoAbierto}
  cerrar={cerrarDialogo}
  etiquetaCerrar={texto('movilCerrar')}
>
  {#if emparejado}
    <p class="nb-emparejado" role="status">
      {texto('movilEmparejado').replace('{nombre}', emparejado)}
    </p>
  {:else if aviso}
    <p class="nb-fallo" role="alert">{aviso}</p>
  {:else if emparejar}
    <p class="nb-ayuda">{texto('movilEmparejarAyuda')}</p>
    <div class="nb-qr-caja" class:caducado={resta === 0}>
      <svg
        class="nb-qr"
        role="img"
        aria-label={texto('movilQr')}
        viewBox={`-4 -4 ${emparejar.qr.lado + 8} ${emparejar.qr.lado + 8}`}
        shape-rendering="crispEdges"
      >
        <rect
          x="-4"
          y="-4"
          width={emparejar.qr.lado + 8}
          height={emparejar.qr.lado + 8}
          fill="#fff"
        />
        <path d={emparejar.qr.trazado} fill="#000" />
      </svg>
    </div>
    <p class="nb-ayuda nb-centrado">{texto('movilCodigoManual')}</p>
    <p class="nb-codigo">{emparejar.codigo}</p>
    <p class="nb-ayuda nb-direccion nb-centrado">{emparejar.direccion}</p>
    <p class="nb-ayuda nb-caduca nb-centrado" aria-live="polite">
      {resta > 0
        ? texto('movilCaduca').replace('{tiempo}', tiempoRestante(resta))
        : texto('movilCaducado')}
    </p>
  {/if}
  <div class="nb-dialogo-botones">
    {#if !emparejado}
      <Button variante="contorno" onclick={() => void pedirCodigo()} deshabilitado={ocupado}>
        {texto('movilOtroCodigo')}
      </Button>
    {/if}
    <Button variante="primario" onclick={cerrarDialogo}>
      {texto('movilCerrar')}
    </Button>
  </div>
</Dialogo>

<Dialogo
  titulo={quitando
    ? texto('movilQuitarTitulo').replace('{nombre}', quitando.nombre)
    : texto('quitar')}
  abierto={quitando !== null}
  cerrar={() => (quitando = null)}
  etiquetaCerrar={texto('movilCerrar')}
>
  {#if quitando}
    <p class="nb-ayuda">
      {texto('movilQuitarAyuda').replace('{nombre}', quitando.nombre)}
    </p>
    <div class="nb-dialogo-botones">
      <Button variante="contorno" onclick={() => (quitando = null)}>
        {texto('movilCancelar')}
      </Button>
      <Button variante="peligro" onclick={() => void revocarConfirmado()}>
        {texto('quitar')}
      </Button>
    </div>
  {/if}
</Dialogo>

<style>
  .nb-dispositivos {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
  }

  .nb-disp-tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-3);
    padding: var(--nb-space-4);
    border: var(--nb-borde-tarjeta);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    box-shadow: var(--nb-sombra-tarjeta);
  }

  .nb-disp-titulo {
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
    margin: 0;
    color: var(--m3c-on-surface);
    font-size: var(--nb-text-md);
    font-weight: 700;
  }

  .nb-disp-titulo :global(svg) {
    color: var(--m3c-primary);
  }

  .nb-fila-cab {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-4);
    font-size: var(--nb-text-sm);
  }

  .nb-fila-texto {
    display: flex;
    flex: 1 1 12rem;
    flex-direction: column;
    gap: var(--nb-space-1);
    min-width: 0;
  }

  .nb-telefonos {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-tel-fila {
    display: flex;
    align-items: center;
    gap: var(--nb-space-3);
    padding: var(--nb-space-2) var(--nb-space-3);
    border-radius: var(--nb-radius-md);
    background: var(--m3c-surface-container);
    font-size: var(--nb-text-sm);
  }

  .nb-tel-icono {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    color: var(--m3c-on-surface-variant);
  }

  .nb-tel-datos {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  .nb-tel-datos strong {
    overflow: hidden;
    font-size: var(--nb-text-sm);
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .nb-tel-datos small {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
  }

  .nb-tel-datos small.vivo {
    color: var(--m3c-primary);
  }

  .nb-tel-acciones {
    display: flex;
    gap: var(--nb-space-2);
    flex-shrink: 0;
  }

  .nb-ayuda {
    margin: 0;
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-sm);
    line-height: 1.45;
  }

  .nb-cortafuegos {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-2);
  }

  .nb-fallo {
    margin: 0;
    color: var(--m3c-error);
    font-size: var(--nb-text-sm);
  }

  .nb-acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
  }

  .nb-qr-caja {
    width: 15rem;
    margin: var(--nb-space-4) auto;
    border-radius: var(--nb-radius-md);
    overflow: hidden;
  }

  .nb-qr-caja.caducado {
    opacity: 0.25;
  }

  .nb-qr {
    display: block;
    width: 100%;
    height: auto;
  }

  .nb-centrado {
    text-align: center;
  }

  .nb-codigo {
    margin: var(--nb-space-2) 0;
    color: var(--m3c-on-surface);
    font-family: monospace;
    font-size: var(--nb-text-xl);
    font-weight: 700;
    letter-spacing: 0.2em;
    text-align: center;
  }

  .nb-direccion {
    font-family: monospace;
  }

  .nb-caduca {
    margin-top: var(--nb-space-1);
    font-variant-numeric: tabular-nums;
  }

  .nb-emparejado {
    margin: 0 0 var(--nb-space-3);
    color: var(--m3c-on-surface);
    font-size: var(--nb-text-md);
  }

  .nb-dialogo-botones {
    display: flex;
    justify-content: flex-end;
    gap: var(--nb-space-2);
    margin-top: var(--nb-space-4);
  }
</style>
