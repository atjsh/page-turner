import { defineConfig } from 'astro/config';

export default defineConfig({
  site: 'https://atjsh.github.io',
  base: '/page-turner',
  vite: { server: { fs: { allow: ['../..'] } } },
});
