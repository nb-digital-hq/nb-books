<!--
  @component
  Una tanda de retos: preguntas con lo que se ha marcado y consultado.

  Contrato: ADR-013 (cuarta enmienda). Ni puntos ni marcas: al terminar se dice lo
  que se reconoció y no se guarda.
-->
<script lang="ts">
  import { tick, untrack } from 'svelte';

  import { studyChallenges } from '$core/ipc';
  import type { Challenge, Locator } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { TEXTOS_DE_PRACTICA } from '$lib/i18n/locales/practica';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import Marco from './MarcoDePractica.svelte';
  import Opciones from './Opciones.svelte';

  interface Props {
    /** La tanda ya pedida por Hoy, para no esperar al entrar. */
    primeros: readonly Challenge[];
    alSalir: () => void;
    alAbrirFuente: (fileId: string, locator: Locator) => void;
  }

  let { primeros, alSalir, alAbrirFuente }: Props = $props();

  const t = $derived(TEXTOS_DE_PRACTICA[idioma()]);

  let retos = $state.raw<readonly Challenge[]>(untrack(() => primeros));
  let i = $state(0);
  let elegida = $state<number | null>(null);
  let bien = $state(0);
  let fallo = $state(false);
  let zona: HTMLElement | undefined = $state();

  const reto = $derived(retos[i] ?? null);

  function elegir(cual: number) {
    if (!reto || elegida !== null) return;
    elegida = cual;
    if (cual === reto.correct) bien += 1;
    void tick().then(() => zona?.querySelector<HTMLElement>('.nb-reto-pie button')?.focus());
  }

  function siguiente() {
    elegida = null;
    i += 1;
  }

  async function otraTanda() {
    try {
      const nuevos = await studyChallenges(crypto.getRandomValues(new Uint32Array(1))[0] ?? 1, 10);
      retos = nuevos;
      i = 0;
      bien = 0;
      elegida = null;
      fallo = false;
    } catch {
      fallo = true;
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
    if (reto && Number.isInteger(numero) && numero >= 1 && numero <= reto.options.length) {
      elegir(numero - 1);
    }
  }
</script>

<svelte:window onkeydown={tecla} />

<div class="nb-retos" bind:this={zona}>
  <Marco
    titulo={t.retos}
    salir={t.salir}
    {alSalir}
    hechas={Math.min(retos.length, i + (elegida === null ? 0 : 1))}
    total={retos.length}
    cuenta={reto ? t.cuentaDe.replace('{i}', `${i + 1}`).replace('{n}', `${retos.length}`) : ''}
  >
    {#if reto}
      <article class="nb-reto">
        <h2>{t[`reto-${reto.kind}`].replace('{palabra}', reto.term ?? '')}</h2>
        <blockquote>{reto.text}</blockquote>
        <Opciones
          opciones={reto.options}
          etiqueta={t[`reto-${reto.kind}`].replace('{palabra}', reto.term ?? '')}
          {elegida}
          correcta={elegida === null ? null : reto.correct}
          alElegir={elegir}
        />
      </article>
      <div class="nb-reto-pie">
        {#if elegida !== null}
          <p role="status">
            <strong>{elegida === reto.correct ? t.correcto : t.incorrecto}</strong>
            <span>{reto.title}</span>
          </p>
          <div class="nb-reto-acciones">
            <Button variante="primario" onclick={siguiente}>{t.siguiente}</Button>
            {#if reto.fileId && reto.locator}
              {@const archivo = reto.fileId}
              {@const donde = reto.locator}
              <Button onclick={() => alAbrirFuente(archivo, donde)}>{t.irAlPasaje}</Button>
            {/if}
          </div>
        {/if}
      </div>
    {:else}
      <div class="nb-reto-fin">
        <span class="nb-reto-hecho"><Icon nombre="comprobado" tamano={32} /></span>
        <h2>{t.retosFin}</h2>
        <p>
          {t.retosFinDetalle.replace('{bien}', `${bien}`).replace('{n}', `${retos.length}`)}
        </p>
        {#if fallo}<p role="alert">{t.noCarga}</p>{/if}
        <div class="nb-reto-acciones">
          <Button onclick={() => void otraTanda()}>{t.otraTanda}</Button>
          <Button variante="primario" onclick={alSalir}>{t.volver}</Button>
        </div>
      </div>
    {/if}
  </Marco>
</div>

<style>
  .nb-retos {
    height: 100%;
  }

  h2,
  p,
  blockquote {
    margin: 0;
  }

  .nb-reto {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-5);
    margin: auto 0;
  }

  .nb-reto h2 {
    font-size: var(--nb-text-md);
    font-weight: 600;
    color: var(--m3c-primary);
  }

  .nb-reto blockquote {
    font-family: var(--nb-font-display);
    font-size: var(--nb-text-xl);
    line-height: 1.5;
    overflow-wrap: anywhere;
  }

  .nb-reto-pie {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-3);
    min-height: 3.5rem;
  }

  .nb-reto-pie p {
    display: flex;
    flex: 1 1 12rem;
    flex-direction: column;
    min-width: 0;
  }

  .nb-reto-pie span,
  .nb-reto-fin p {
    font-size: var(--nb-text-sm);
    color: var(--m3c-on-surface-variant);
  }

  .nb-reto-acciones {
    display: flex;
    flex-wrap: wrap;
    gap: var(--nb-space-2);
  }

  .nb-reto-fin {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--nb-space-3);
    margin: auto;
    text-align: center;
  }

  .nb-reto-hecho {
    display: grid;
    place-items: center;
    width: 4.5rem;
    height: 4.5rem;
    border-radius: var(--nb-radius-full);
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }
</style>
