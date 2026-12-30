<!--
  @component
  Los locutores en Ajustes: quién lee cada idioma, oírlos antes de elegir, descargarlos,
  quitarlos y cómo leen.

  Los que ya bajó NB Sound aparecen instalados y no se quitan desde aquí, porque no son
  de esta aplicación.

  Contrato: docs/architecture/voice-services.md, sección 5.5.
-->
<script lang="ts">
  import { onDomainEvent, rutaDeImagen, synthesizeNeuralSpeech } from '$core/ipc';
  import type {
    AiInstallProgress,
    Announcer,
    Announcers,
    AnnouncerStyle,
    SettingValue
  } from '$lib/bindings';
  import { idioma } from '$lib/i18n';
  import { mensajeDeError } from '$lib/i18n/errores';
  import { elegirVoz, idiomaBase, leerElegidos } from '$lib/voz/eleccion';
  import { leerEstilo } from '$lib/voz/locutores';
  import { fraseDeMuestra, type MuestraDeVoz } from '$lib/voz/muestra.svelte';

  import Button from '../Button.svelte';
  import Icon from '../Icon.svelte';
  import Range from '../Range.svelte';
  import Spinner from '../Spinner.svelte';
  import BotonOir from './BotonOir.svelte';
  import PruebaDeVelocidad from './PruebaDeVelocidad.svelte';
  import { lecturaDeVoz } from './tipos';

  interface Props {
    texto: (clave: string) => string;
    /** Las dos preferencias, tal como están guardadas. */
    estilo: string;
    elegidos: string;
    avance: AiInstallProgress | null;
    muestra: MuestraDeVoz;
    /** Avisa cuando está guardada. */
    alCambiar: (clave: string, valor: SettingValue) => unknown;
    alDescargar?: (id: string, host: string) => void;
    alCancelar?: () => void;
    alQuitar?: (id: string) => void;
  }

  let {
    texto,
    estilo,
    elegidos,
    avance,
    muestra,
    alCambiar,
    alDescargar,
    alCancelar,
    alQuitar
  }: Props = $props();

  let vista = $state<Announcers | null>(null);
  let fallo = $state<string | null>(null);
  let confirmando = $state<string | null>(null);

  async function cargar() {
    try {
      const { announcers } = await import('$core/ipc/voz');
      vista = await announcers();
    } catch (e) {
      fallo = mensajeDeError(e);
    }
  }

  $effect(() => {
    void cargar();
    const final = onDomainEvent('AiModelFinished', () => void cargar());
    return () => {
      clearTimeout(espera);
      void final.then((quitar) => quitar());
    };
  });

  const comoLeen = $derived(leerEstilo(estilo));
  const porIdioma = $derived(leerElegidos(elegidos));

  const nombres = $derived(new Intl.DisplayNames([idioma()], { type: 'language' }));
  const regiones = $derived(new Intl.DisplayNames([idioma()], { type: 'region' }));
  const megas = (bytes: number) => `${Math.round(bytes / 1024 ** 2)} MB`;

  /** Los tres idiomas, con el de la interfaz primero, y quién lee cada uno. */
  const grupos = $derived.by(() => {
    const voces = vista?.voices ?? [];
    const lenguas = [...new Set(voces.map((v) => idiomaBase(v.language)))];
    lenguas.sort((a, b) => Number(b === idioma()) - Number(a === idioma()));
    return lenguas.map((lengua) => {
      const suyas = voces.filter((v) => idiomaBase(v.language) === lengua);
      const instaladas = suyas.filter((v) => v.installed);
      const lee = elegirVoz(
        instaladas.map((v) => ({ id: v.id, nombre: v.name, idioma: v.language })),
        { documento: lengua, interfaz: lengua, guardada: porIdioma[lengua] ?? null }
      );
      return { lengua, voces: suyas, lee: suyas.find((v) => v.id === lee) ?? null };
    });
  });

  const ficha = (voz: Announcer) =>
    `${texto(voz.woman ? 'locutorMujer' : 'locutorHombre')} · ${
      regiones.of(voz.language.split('-')[1] ?? '') ?? voz.language
    }`;

  /** La última que se oyó: con ella suena lo que se cambie en «Cómo leen». */
  let ultima = $state<string | null>(null);
  const dePrueba = $derived.by(() => {
    const instaladas = (vista?.voices ?? []).filter((v) => v.installed);
    return instaladas.find((v) => v.id === ultima) ?? grupos.find((g) => g.lee)?.lee ?? null;
  });

  /** Instalada dice la frase con el estilo elegido; sin instalar, la grabación incluida. */
  function sonar(voz: Announcer, antes: unknown = null) {
    fallo = null;
    ultima = voz.id;
    muestra
      .tocar(voz.id, async () => {
        await antes;
        if (!voz.installed) return `/muestras/${voz.id}.opus`;
        return rutaDeImagen(await synthesizeNeuralSpeech(fraseDeMuestra(voz.language), voz.id, 1));
      })
      .catch((e: unknown) => {
        fallo = e instanceof Error ? texto('vozNoSuena') : mensajeDeError(e);
      });
  }

  function oir(voz: Announcer) {
    if (muestra.suena === voz.id) muestra.parar();
    else sonar(voz);
  }

  function elegir(lengua: string, voz: Announcer) {
    void alCambiar('announcer_voices', JSON.stringify({ ...porIdioma, [lengua]: voz.id }));
    sonar(voz);
  }

  /** Suena al soltar, y no con cada paso del deslizador. */
  const ESPERA = 350;
  let espera: ReturnType<typeof setTimeout> | undefined;
  function cambiarEstilo(parte: Partial<AnnouncerStyle>) {
    muestra.parar();
    // El estilo lo lee el runtime de la preferencia: hay que esperar a que esté guardada.
    const guardado = alCambiar('announcer_style', JSON.stringify({ ...comoLeen, ...parte }));
    clearTimeout(espera);
    espera = setTimeout(() => {
      if (dePrueba) sonar(dePrueba, guardado);
    }, ESPERA);
  }

  const EXPRESIONES = ['serena', 'natural', 'viva'] as const;
  const PAUSAS = ['cortas', 'normales', 'largas'] as const;
</script>

{#if fallo}<p class="nb-fallo" role="alert">{fallo}</p>{/if}

{#if vista && !vista.supported}
  <p class="nb-ayuda" role="status">{texto('locutoresSinMotor')}</p>
{:else if vista}
  <p class="nb-ayuda">{texto('locutoresAyuda')}</p>

  {#each grupos as grupo (grupo.lengua)}
    <section class="nb-modelo" aria-labelledby="nb-locutores-{grupo.lengua}">
      <header class="nb-modelo-cabecera">
        <h3 id="nb-locutores-{grupo.lengua}" class="nb-modelo-nombre nb-lengua">
          {nombres.of(grupo.lengua)}
        </h3>
        <span class="nb-ayuda" role="status">
          {grupo.lee ? `${texto('locutorLee')} ${grupo.lee.name}` : texto('locutorNinguno')}
        </span>
      </header>

      <ul class="nb-locutores">
        {#each grupo.voces as voz (voz.id)}
          {@const lee = grupo.lee?.id === voz.id}
          {@const suya = avance?.modelId === voz.id ? avance : null}
          <li class="nb-locutor" data-lee={lee || undefined}>
            <span class="nb-quien">
              <strong>{voz.name}</strong>
              <span class="nb-ayuda">{ficha(voz)}</span>
            </span>
            <BotonOir id={voz.id} nombre={voz.name} {muestra} {texto} onclick={() => oir(voz)} />
            <span class="nb-acciones">
              {#if suya}
                <span class="nb-ayuda" role="status">
                  {#if suya.done >= suya.total}
                    <Spinner etiqueta={texto('velocidadMidiendo')} enLinea />
                    {texto('velocidadMidiendo')}
                  {:else}
                    {Math.floor((suya.done / Math.max(suya.total, 1)) * 100)} %
                  {/if}
                </span>
                {#if suya.done < suya.total}
                  <Button onclick={() => alCancelar?.()}>{texto('modeloCancelar')}</Button>
                {/if}
              {:else if voz.installed}
                {#if lee}
                  <span class="nb-ayuda nb-elegido">
                    <Icon nombre="voz" tamano={16} />
                    {texto('locutorElegido')}
                  </span>
                {:else}
                  <Button onclick={() => elegir(grupo.lengua, voz)}>
                    {texto('locutorUsar')}
                  </Button>
                {/if}
                {#if !voz.shared}
                  <Button onclick={() => alQuitar?.(voz.id)}>{texto('modeloQuitar')}</Button>
                {/if}
              {:else if confirmando !== voz.id}
                <Button deshabilitado={avance !== null} onclick={() => (confirmando = voz.id)}>
                  {texto('modeloDescargar')} · {megas(voz.downloadBytes)}
                </Button>
              {/if}
            </span>

            {#if confirmando === voz.id && !voz.installed && !suya}
              <div class="nb-modelo-confirmar nb-entera">
                <p class="nb-ayuda">
                  {texto('modeloDeQuien')} <strong>{vista.author}</strong>{texto(
                    'modeloBajoLicencia'
                  )}
                  <strong>{voz.licence}</strong>{#if voz.credit}&nbsp;({voz.credit}){/if}.
                  {texto('modeloSeDescargaDe')}
                  <strong>{vista.host}</strong>. {texto('vozQueNoSale')}
                </p>
                <div class="nb-acciones-diagnostico">
                  <Button
                    onclick={() => {
                      confirmando = null;
                      alDescargar?.(voz.id, vista?.host ?? '');
                    }}
                  >
                    {texto('modeloAutorizarYDescargar')}
                  </Button>
                  <Button onclick={() => (confirmando = null)}>
                    {texto('modeloNoDescargar')}
                  </Button>
                </div>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/each}

  <section class="nb-modelo" aria-labelledby="nb-locutores-estilo">
    <header class="nb-modelo-cabecera">
      <h3 id="nb-locutores-estilo" class="nb-modelo-nombre">{texto('locutorComoLeen')}</h3>
      {#if dePrueba}
        {@const quien = dePrueba}
        <BotonOir
          id={quien.id}
          nombre={quien.name}
          etiqueta={`${texto('locutorOir')} ${quien.name}`}
          {muestra}
          {texto}
          onclick={() => oir(quien)}
        />
      {/if}
    </header>
    <div class="nb-gusto">
      <span id="nb-locutor-expresion">{texto('locutorExpresion')}</span>
      <div class="nb-topes" role="radiogroup" aria-labelledby="nb-locutor-expresion">
        {#each EXPRESIONES as valor (valor)}
          <button
            type="button"
            role="radio"
            class="nb-tope"
            aria-checked={comoLeen.expresion === valor}
            onclick={() => cambiarEstilo({ expresion: valor })}
          >
            {texto(`locutorExpresion-${valor}`)}
          </button>
        {/each}
      </div>
    </div>
    <div class="nb-gusto">
      <span id="nb-locutor-pausas">{texto('locutorPausas')}</span>
      <div class="nb-topes" role="radiogroup" aria-labelledby="nb-locutor-pausas">
        {#each PAUSAS as valor (valor)}
          <button
            type="button"
            role="radio"
            class="nb-tope"
            aria-checked={comoLeen.pausas === valor}
            onclick={() => cambiarEstilo({ pausas: valor })}
          >
            {texto(`locutorPausas-${valor}`)}
          </button>
        {/each}
      </div>
    </div>
    <div class="nb-gusto">
      <span>{texto('locutorTono')}</span>
      <span class="nb-tono">
        <span class="nb-ayuda">{texto('locutorTonoGrave')}</span>
        <Range
          etiqueta={texto('locutorTono')}
          valor={comoLeen.tono}
          minimo={-3}
          maximo={3}
          alCambiar={(tono) => cambiarEstilo({ tono })}
        />
        <span class="nb-ayuda">{texto('locutorTonoAgudo')}</span>
      </span>
    </div>
    <p class="nb-ayuda">{texto('locutorComoLeenAyuda')}</p>
  </section>

  {#if grupos.some((g) => g.lee)}
    <section class="nb-modelo" aria-labelledby="nb-locutores-velocidad">
      <h3 id="nb-locutores-velocidad" class="nb-modelo-nombre">{texto('velocidadEnEsteEquipo')}</h3>
      <p class="nb-ayuda">{texto('velocidadNoSuena')}</p>
      {#each grupos as grupo (grupo.lengua)}
        {#if grupo.lee}
          {@const quien = grupo.lee}
          <PruebaDeVelocidad
            id={quien.id}
            nombre={quien.name}
            prueba={quien.speed}
            lectura={(valor) => `${quien.name}: ${lecturaDeVoz(valor, texto, idioma())}`}
            {texto}
            alMedir={() => void cargar()}
          />
        {/if}
      {/each}
    </section>
  {/if}
{/if}

<style>
  .nb-lengua::first-letter {
    text-transform: uppercase;
  }

  .nb-locutores {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .nb-locutor {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--nb-space-2) var(--nb-space-3);
    padding: var(--nb-space-2);
    border-radius: var(--nb-radius-md);
  }

  .nb-locutor[data-lee] {
    background: var(--m3c-surface-container-highest);
  }

  .nb-quien {
    display: flex;
    flex: 1 1 6rem;
    flex-direction: column;
    color: var(--m3c-on-surface);
  }

  .nb-acciones {
    display: flex;
    margin-left: auto;
    flex-wrap: wrap;
    justify-content: flex-end;
    min-width: 10.5rem;
    align-items: center;
    gap: var(--nb-space-2);
  }

  .nb-elegido {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-1);
  }

  .nb-entera {
    flex-basis: 100%;
  }

  .nb-gusto {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-space-2) var(--nb-space-4);
    color: var(--m3c-on-surface);
  }

  .nb-tono {
    display: flex;
    flex: 0 1 20rem;
    align-items: center;
    gap: var(--nb-space-2);
  }
</style>
