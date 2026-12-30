<!--
  @component
  La sesión de repaso: una tarjeta cada vez, con el teclado o con el ratón.

  Contrato: ADR-013 (cuarta enmienda). La lógica de la cola está en
  `$lib/estudio/sesion`: lo que no se recuerda vuelve al final y solo se apunta la
  primera respuesta.
-->
<script lang="ts">
  import { onMount, tick } from 'svelte';

  import { reviewStudyCard, studyCards } from '$core/ipc';
  import type { Locator, ReviewRating } from '$lib/bindings';
  import { empezar, responder, type Sesion } from '$lib/estudio/sesion';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_PRACTICA } from '$lib/i18n/locales/practica';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import Marco from './MarcoDePractica.svelte';
  import Opciones from './Opciones.svelte';

  interface Props {
    alSalir: () => void;
    alPracticar?: () => void;
    alAbrirFuente: (fileId: string, locator: Locator) => void;
  }

  let { alSalir, alPracticar, alAbrirFuente }: Props = $props();

  /** Cuántas entran en una sesión. Con más, se ofrece seguir al terminar. */
  const POR_SESION = 50;
  const NOTAS: ReadonlyArray<readonly [ReviewRating, 'otraVez' | 'dificil' | 'bien' | 'facil']> = [
    ['again', 'otraVez'],
    ['hard', 'dificil'],
    ['good', 'bien'],
    ['easy', 'facil']
  ];

  const t = $derived(TEXTOS_DE_PRACTICA[idioma()]);

  let sesion = $state.raw<Sesion | null>(null);
  let fallo = $state<'leer' | 'guardar' | null>(null);
  let descubierta = $state(false);
  let elegida = $state<number | null>(null);
  let guardando = $state(false);
  let quedan = $state(0);
  let zona: HTMLElement | undefined = $state();

  const turno = $derived(sesion?.cola[0] ?? null);
  const terminada = $derived(sesion !== null && sesion.cola.length === 0);

  async function leer() {
    fallo = null;
    try {
      sesion = empezar(await studyCards(null, POR_SESION, 0, true));
    } catch {
      fallo = 'leer';
    }
  }

  onMount(() => void leer());

  // El foco sigue a lo que toca hacer: así basta con Intro y los números.
  async function enfocar(selector: string) {
    await tick();
    zona?.querySelector<HTMLElement>(selector)?.focus();
  }

  $effect(() => {
    if (!turno) return;
    void enfocar('.nb-sesion-mostrar button');
  });

  function mostrar() {
    descubierta = true;
    void enfocar('[data-nota="good"] button');
  }

  function elegir(i: number) {
    elegida = i;
    mostrar();
  }

  async function calificar(nota: ReviewRating) {
    if (!sesion || !turno || guardando) return;
    guardando = true;
    fallo = null;
    try {
      if (!turno.repite) await reviewStudyCard(turno.tarjeta.id, nota);
      const siguiente = responder(sesion, nota);
      if (siguiente.cola.length === 0) {
        quedan = (await studyCards(null, POR_SESION, 0, true)).length;
      }
      descubierta = false;
      elegida = null;
      sesion = siguiente;
    } catch {
      fallo = 'guardar';
    } finally {
      guardando = false;
    }
  }

  function tecla(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey || e.repeat) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      alSalir();
      return;
    }
    const numero = Number(e.key);
    if (!turno || !Number.isInteger(numero) || numero < 1) return;
    if (descubierta) {
      const nota = NOTAS[numero - 1];
      if (nota) void calificar(nota[0]);
    } else if (turno.tarjeta.options && numero <= turno.tarjeta.options.length) {
      elegir(numero - 1);
    }
  }
</script>

<svelte:window onkeydown={tecla} />

<div class="nb-sesion" bind:this={zona}>
  <Marco
    titulo={t.sesion}
    salir={t.salir}
    {alSalir}
    hechas={sesion?.respondidas ?? 0}
    total={sesion?.total ?? 0}
    cuenta={sesion && turno && !turno.repite
      ? t.cuentaDe.replace('{i}', `${sesion.respondidas + 1}`).replace('{n}', `${sesion.total}`)
      : ''}
  >
    {#if fallo === 'leer'}
      <div class="nb-sesion-fin">
        <p role="alert">{t.noCarga}</p>
        <Button onclick={() => void leer()}>{t.reintentar}</Button>
      </div>
    {:else if turno}
      {@const tarjeta = turno.tarjeta}
      <article class="nb-sesion-tarjeta">
        <p class="nb-sesion-libro">
          {tarjeta.title}{turno.repite ? ` · ${t.repite}` : ''}
        </p>
        <h2 class="nb-sesion-anverso">{tarjeta.front}</h2>

        {#if tarjeta.options}
          <Opciones
            opciones={tarjeta.options}
            etiqueta={tarjeta.front}
            {elegida}
            correcta={descubierta ? tarjeta.correct : null}
            alElegir={elegir}
          />
        {/if}

        {#if descubierta}
          <div class="nb-sesion-respuesta" role="status">
            {#if tarjeta.options}
              <strong>{elegida === tarjeta.correct ? t.correcto : t.incorrecto}</strong>
            {/if}
            {#if tarjeta.back}<p>{tarjeta.back}</p>{/if}
          </div>
          {#if tarjeta.fileId && tarjeta.sources[0]}
            {@const archivo = tarjeta.fileId}
            {@const fuente = tarjeta.sources[0]}
            <button
              type="button"
              class="nb-sesion-fuente"
              onclick={() => alAbrirFuente(archivo, fuente)}
            >
              <Icon nombre="lector" tamano={18} />
              {t.irAlPasaje}
            </button>
          {/if}
        {/if}
      </article>

      <div class="nb-sesion-pie">
        {#if fallo === 'guardar'}<p class="nb-sesion-fallo" role="alert">{t.noGuardada}</p>{/if}
        {#if descubierta}
          <p id="nb-sesion-costo">{t.cuantoCosto}</p>
          <div class="nb-sesion-notas" role="group" aria-labelledby="nb-sesion-costo">
            {#each NOTAS as [nota, clave], i (nota)}
              <span data-nota={nota}>
                <Button
                  variante={nota === 'good' ? 'primario' : 'secundario'}
                  deshabilitado={guardando}
                  onclick={() => void calificar(nota)}
                >
                  {t[clave]} <kbd aria-hidden="true">{i + 1}</kbd>
                </Button>
              </span>
            {/each}
          </div>
        {:else if !tarjeta.options}
          <div class="nb-sesion-mostrar">
            <Button variante="primario" onclick={mostrar}>{t.mostrar}</Button>
          </div>
        {/if}
      </div>
    {:else if terminada && sesion}
      <div class="nb-sesion-fin">
        <span class="nb-sesion-hecho"><Icon nombre="comprobado" tamano={32} /></span>
        <h2>{sesion.total === 0 ? t.alDia : t.sesionFin}</h2>
        <p>
          {#if sesion.total === 0}
            {t.alDiaDetalle}
          {:else if sesion.total === 1}
            {t.sesionFinUna}
          {:else}
            {t.sesionFinDetalle
              .replace('{n}', `${sesion.respondidas}`)
              .replace('{bien}', `${sesion.recordadas}`)}
          {/if}
        </p>
        <div class="nb-sesion-notas">
          {#if quedan > 0}
            <Button variante="primario" onclick={() => void leer()}
              >{t.seguirRepasando.replace('{n}', `${quedan}`)}</Button
            >
          {:else if alPracticar}
            <Button onclick={alPracticar}>{t.practicar}</Button>
          {/if}
          <Button variante={quedan > 0 ? 'secundario' : 'primario'} onclick={alSalir}
            >{t.volver}</Button
          >
        </div>
      </div>
    {/if}
  </Marco>
</div>

<style>
  .nb-sesion {
    height: 100%;
  }

  .nb-sesion p,
  .nb-sesion h2 {
    margin: 0;
  }

  .nb-sesion-tarjeta {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-5);
    margin: auto 0;
  }

  .nb-sesion-libro,
  .nb-sesion-pie > p {
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-sesion-anverso {
    font-family: var(--nb-font-display);
    font-size: var(--nb-text-xl);
    font-weight: 500;
    line-height: 1.4;
    overflow-wrap: anywhere;
  }

  .nb-sesion-respuesta {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-2);
    padding-top: var(--nb-space-5);
    border-top: 1px solid var(--m3c-outline-variant);
    font-size: var(--nb-text-lg);
    line-height: 1.6;
    overflow-wrap: anywhere;
  }

  .nb-sesion-fuente {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: var(--nb-space-2);
    padding: 0;
    border: none;
    background: transparent;
    color: var(--m3c-primary);
    font: inherit;
    font-size: var(--nb-text-sm);
    cursor: pointer;
  }

  .nb-sesion-fuente:hover {
    text-decoration: underline;
  }

  .nb-sesion-pie,
  .nb-sesion-fin {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--nb-space-3);
    text-align: center;
  }

  /* Reservado: al descubrir la respuesta la tarjeta no da un salto. */
  .nb-sesion-pie {
    justify-content: flex-end;
    min-height: 5.5rem;
  }

  .nb-sesion-fin {
    margin: auto;
  }

  .nb-sesion-fin p {
    color: var(--m3c-on-surface-variant);
  }

  .nb-sesion-pie .nb-sesion-fallo {
    color: var(--m3c-error);
  }

  .nb-sesion-hecho {
    display: grid;
    place-items: center;
    width: 4.5rem;
    height: 4.5rem;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  .nb-sesion-notas {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--nb-space-2);
  }

  kbd {
    margin-left: var(--nb-space-1);
    font-family: inherit;
    font-size: var(--nb-text-xs);
    font-variant-numeric: tabular-nums;
  }

  .nb-sesion-mostrar {
    display: flex;
  }
</style>
