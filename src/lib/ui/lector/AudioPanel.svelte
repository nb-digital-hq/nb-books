<!--
  @component
  Reproducción de audiolibro preparado dentro del panel de voz del lector.

  Preparar audiolibros nuevos vive únicamente en `AudiolibrosPanel`; aquí solo se
  escucha lo ya preparado (siguiendo el texto desde donde va la lectura) o se abre
  el preparador.
-->
<script lang="ts">
  import { onDomainEvent } from '$core/ipc';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_PANELES } from '$lib/i18n/locales/paneles';
  import { TEXTOS_DE_AUDIO } from '$lib/i18n/locales/audio';
  import { mensajeDeError } from '$lib/i18n/errores';
  import type { AudioScope, Locator, NavigationEntry, PreparedAudio } from '$lib/bindings';
  import type { ReproductorDePreparado } from '$lib/voz/reproductor.svelte';

  import { capituloDe } from './capitulo';

  import Button from '../Button.svelte';

  interface Props {
    editionId: string;
    titulo: string;
    entradas: NavigationEntry[];
    actual: Locator;
    voz?: string | null;
    reproductor: ReproductorDePreparado;
    alAbrirPreparador?: () => void;
    etiquetas?: Readonly<Record<string, string>>;
  }

  let {
    editionId,
    titulo,
    entradas,
    actual,
    voz = null,
    reproductor,
    alAbrirPreparador,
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

  const capitulo = $derived(capituloDe(entradas, actual));
  const alcance = $derived<AudioScope>({
    kind: 'chapter',
    editionId,
    hrefs: capitulo.hrefs,
    fromPosition: capitulo.desde,
    toPosition: capitulo.hasta,
    title: capitulo.titulo || titulo
  });
  const delLibro = $derived<AudioScope>({ kind: 'book', editionId, title: titulo });

  let delCapitulo = $state<PreparedAudio | null>(null);
  let libroEntero = $state<PreparedAudio | null>(null);
  let fallo = $state<string | null>(null);
  let pidiendo = $state(false);

  const listo = $derived(delCapitulo ?? libroEntero);
  const esElLibro = $derived(!delCapitulo && libroEntero !== null);
  const cargado = $derived(listo !== null && reproductor.preparado?.path === listo.path);

  async function mirar() {
    try {
      fallo = null;
      const { preparedAudio } = await comandos();
      [delCapitulo, libroEntero] = await Promise.all([
        preparedAudio(alcance, voz),
        preparedAudio(delLibro, voz)
      ]);
    } catch (e) {
      fallo = mensajeDeError(e);
    }
  }

  $effect(() => {
    void alcance;
    void mirar();
  });

  $effect(() => {
    const sub = onDomainEvent('AudioJobFinished', (evento) => {
      if (evento.editionId === editionId) void mirar();
    });
    return () => void sub.then((q) => q());
  });

  async function escucharDesdeAqui() {
    if (!listo) return;
    await reproductor.cargar(listo);
    reproductor.desde(actual);
  }

  async function regenerar() {
    const queAlcance = esElLibro ? delLibro : alcance;
    pidiendo = true;
    try {
      const { startAudio } = await comandos();
      await startAudio(queAlcance, voz);
    } catch (e) {
      fallo = mensajeDeError(e);
    } finally {
      pidiendo = false;
    }
  }

  async function quitar() {
    if (!listo) return;
    const deQue = esElLibro ? delLibro : alcance;
    if (cargado) reproductor.parar();
    const { forgetAudio } = await comandos();
    await forgetAudio(deQue);
    await mirar();
  }

  function duracion(segundos: number): string {
    const minutos = Math.floor(segundos / 60);
    if (minutos < 1) return `${Math.max(1, Math.round(segundos))} s`;
    if (minutos < 60) return `${minutos} min`;
    return `${numero.format(minutos / 60)} h`;
  }

  const megas = (bytes: number) => `${numero.format(bytes / 1024 ** 2)} MB`;
</script>

<section class="nb-preparar">
  <h3 class="nb-preparar-titulo">{texto('audiolibrosTitulo')}</h3>

  {#if fallo}
    <p class="nb-fallo" role="alert">{fallo}</p>
  {/if}

  {#if listo}
    <p class="nb-preparar-avance" role="status">
      {listo.status === 'partial'
        ? texto(esElLibro ? 'prepararLibroAMedias' : 'prepararAMedias')
        : texto(esElLibro ? 'prepararLibroListo' : 'prepararListo')}
      · {duracion(listo.durationMs / 1000)} · {megas(listo.bytes)}
    </p>
    <p class="nb-preparar-ayuda" role="status">
      {#if listo.voiceName}{texto('preparadoConVoz').replace('{voz}', listo.voiceName)}.{/if}
      {#if !listo.matchesCurrent}{texto('preparadoVozDiferente')}{/if}
    </p>
    <div class="nb-preparar-acciones">
      {#if cargado}
        <Button variante="primario" onclick={() => reproductor.alternar()}>
          {reproductor.sonando ? texto('prepararPausar') : texto('prepararSeguirEscuchando')}
        </Button>
      {/if}
      <Button
        variante={cargado ? 'secundario' : 'primario'}
        onclick={() => void escucharDesdeAqui()}
      >
        {texto('prepararDesdeAqui')}
      </Button>
      <label class="nb-preparar-seguir">
        <input type="checkbox" bind:checked={reproductor.seguir} />
        {texto('prepararSeguirTexto')}
      </label>
    </div>
    {#if cargado && reproductor.marca >= 0}
      <p class="nb-preparar-ayuda">
        {texto('prepararFragmento')}
        {reproductor.marca + 1}
        {texto('prepararDe')}
        {listo.marks.length}
      </p>
    {/if}
    {#if reproductor.fallo && cargado}
      <p class="nb-fallo" role="alert">{texto('prepararNoSuena')}</p>
    {/if}
    <div class="nb-preparar-acciones">
      {#if !listo.matchesCurrent || listo.status === 'partial'}
        <Button variante="secundario" onclick={() => void regenerar()} deshabilitado={pidiendo}>
          {listo.matchesCurrent ? texto('prepararEntero') : texto('prepararRegenerar')}
        </Button>
      {/if}
      <Button onclick={() => void quitar()}>
        {esElLibro ? texto('prepararQuitarLibro') : texto('prepararOlvidar')}
      </Button>
    </div>
  {:else if alAbrirPreparador}
    <p class="nb-preparar-ayuda">{texto('audiolibrosDondeSeEscucha')}</p>
    <div class="nb-preparar-acciones">
      <Button variante="secundario" onclick={alAbrirPreparador}>
        {texto('audiolibrosAbrirPreparador')}
      </Button>
    </div>
  {/if}
</section>

<style>
  .nb-preparar {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    padding-block-start: var(--nb-space-3);
    border-block-start: 1px solid var(--nb-border);
  }

  .nb-preparar-titulo {
    margin: 0;
    font-size: var(--nb-text-md);
    font-weight: 600;
    color: var(--nb-text);
  }

  .nb-preparar-ayuda {
    margin: 0;
    font-size: var(--nb-text-sm);
    color: var(--nb-text-muted);
  }

  .nb-preparar-avance {
    margin: 0;
    font-size: var(--nb-text-sm);
    color: var(--nb-text);
  }

  .nb-preparar-acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
    align-items: center;
  }

  .nb-preparar-seguir {
    display: inline-flex;
    gap: var(--nb-space-1);
    align-items: center;
    font-size: var(--nb-text-sm);
    color: var(--nb-text);
  }

  .nb-fallo {
    margin: 0;
    color: var(--m3c-error);
    font-size: var(--nb-text-sm);
  }
</style>
