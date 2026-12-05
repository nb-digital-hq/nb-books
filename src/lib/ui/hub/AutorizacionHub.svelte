<!--
  @component
  Diálogo de consentimiento local cuando NB Hub solicita vincularse con NB Books.
-->
<script lang="ts">
  import { onMount } from 'svelte';

  import { NbError } from '$core/ipc';
  import {
    escucharEvento,
    type EstadoEnlaceHub,
    estadoEnlaceHub,
    responderHub
  } from '$core/ipc/hub';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_HUB } from '$lib/i18n/locales/hub';

  import { notificar } from '../avisos.svelte';
  import Button from '../Button.svelte';

  const t = $derived(TEXTOS_HUB[idioma()]);
  let estado = $state<EstadoEnlaceHub | null>(null);
  let ocupado = $state(false);
  let dialogo: HTMLDialogElement | undefined = $state();
  let activo = false;
  let revision = 0;

  async function cargar() {
    const actual = ++revision;
    const siguiente = await estadoEnlaceHub();
    if (activo && actual === revision) estado = siguiente;
  }

  $effect(() => {
    const pendiente = Boolean(estado?.pendiente);
    if (!dialogo) return;
    if (pendiente && !dialogo.open) {
      dialogo.showModal();
    } else if (!pendiente && dialogo.open) {
      dialogo.close();
    }
  });

  onMount(() => {
    activo = true;
    let soltar: (() => void) | undefined;
    void (async () => {
      soltar = await escucharEvento<void>('hub:cambio', () => {
        void cargar().catch(() => {});
      });
      if (!activo) {
        soltar();
        return;
      }
      await cargar();
    })().catch(() => {});
    return () => {
      activo = false;
      revision++;
      soltar?.();
    };
  });

  async function responder(permitir: boolean) {
    const id = estado?.pendiente?.id;
    if (!id || ocupado) return;
    ocupado = true;
    try {
      await responderHub(id, permitir);
    } catch (causa) {
      if (!(causa instanceof NbError && causa.code === 'CANCELLED')) notificar.error(t.fallo);
    } finally {
      ocupado = false;
      await cargar().catch(() => {});
    }
  }
</script>

<dialog
  class="nb-dialogo"
  bind:this={dialogo}
  aria-labelledby="nb-hub-consent-titulo"
  oncancel={(e) => {
    e.preventDefault();
    void responder(false);
  }}
>
  <h2 id="nb-hub-consent-titulo" class="nb-dialogo-titulo">{t.solicitud}</h2>
  <p class="nb-dialogo-texto">
    {t.alcance(estado?.pendiente?.cambiar ?? false, estado?.pendiente?.observar ?? false)}
  </p>
  <div class="nb-dialogo-acciones">
    <Button deshabilitado={ocupado} onclick={() => void responder(false)}>
      {t.cancelar}
    </Button>
    <Button variante="primario" deshabilitado={ocupado} onclick={() => void responder(true)}>
      {ocupado ? t.trabajando : t.permitir}
    </Button>
  </div>
</dialog>

<style>
  .nb-dialogo {
    max-width: 28rem;
    padding: var(--nb-space-5);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radius-lg);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .nb-dialogo-titulo {
    margin: 0 0 var(--nb-space-3);
    font-size: var(--nb-text-lg);
  }

  .nb-dialogo-texto {
    margin: 0 0 var(--nb-space-4);
    color: var(--m3c-on-surface-variant);
    line-height: 1.5;
  }

  .nb-dialogo-acciones {
    display: flex;
    justify-content: flex-end;
    gap: var(--nb-space-3);
  }
</style>
