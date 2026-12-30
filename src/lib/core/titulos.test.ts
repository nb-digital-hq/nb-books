import { describe, expect, it } from 'vitest';
import type { NavigationEntry } from '$lib/bindings';
import { indiceLimpio } from './titulos';

const entrada = (title: string, children: NavigationEntry[] = []): NavigationEntry =>
  ({ title, locator: { href: `${title}.xhtml` }, children }) as unknown as NavigationEntry;

describe('indiceLimpio', () => {
  it('quita el pie de ilustración a cualquier profundidad y conserva a dónde lleva', () => {
    const [parte] = indiceLimpio([
      entrada('PART ONE', [entrada('Piling up the fire. CHAPTER XI.')])
    ]);
    expect(parte?.title).toBe('PART ONE');
    expect(parte?.children[0]?.title).toBe('CHAPTER XI');
    expect(parte?.children[0]?.locator.href).toBe('Piling up the fire. CHAPTER XI..xhtml');
  });
});
