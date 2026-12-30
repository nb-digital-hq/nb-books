import { afterEach, describe, expect, it, vi } from 'vitest';

const createBookmark = vi.hoisted(() => vi.fn());
vi.mock('$lib/core/ipc/index.ts', () => ({ createBookmark }));

import { ponerMarcador } from './marcador.ts';

describe('ponerMarcador', () => {
  afterEach(() => vi.useRealTimers());

  it('distingue el recién puesto del que ya estaba', async () => {
    vi.useFakeTimers({ now: new Date('2026-12-30T05:00:00.500Z') });
    createBookmark.mockResolvedValueOnce({ createdAt: '2026-12-30T05:00:00.500Z' });
    expect(await ponerMarcador('f')).toBe('marcadorPuesto');
    createBookmark.mockResolvedValueOnce({ createdAt: '2026-12-30T04:59:58.120Z' });
    expect(await ponerMarcador('f')).toBe('marcadorYaEstaba');
    expect(createBookmark).toHaveBeenCalledWith('f');
  });
});
