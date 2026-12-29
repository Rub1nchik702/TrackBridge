import type { Config } from 'tailwindcss';

const config: Config = {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        room: 'var(--bg-room)',
        stage: 'var(--bg-stage)',
        raised: 'var(--bg-raised)',
        'raised-hover': 'var(--bg-raised-hover)',
        veil: 'var(--border-veil)',
        'veil-strong': 'var(--border-strong)',
        ink: 'var(--text-primary)',
        'ink-muted': 'var(--text-muted)',
        'ink-subtle': 'var(--text-subtle)',
        accent: 'var(--accent)',
        'on-accent': 'var(--on-accent)',
        warn: 'var(--state-warn)',
        danger: 'var(--state-danger)',
      },
      fontFamily: {
        sans: ['var(--font-ui)'],
        mono: ['var(--font-mono)'],
      },
      borderRadius: {
        card: 'var(--radius-card)',
        tile: 'var(--radius-tile)',
        input: 'var(--radius-input)',
      },
      transitionTimingFunction: {
        'ui-out': 'var(--ease-out)',
        'ui-in-out': 'var(--ease-in-out)',
      },
    },
  },
  plugins: [],
};

export default config;
