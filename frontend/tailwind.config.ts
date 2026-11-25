import type { Config } from 'tailwindcss';
import defaultTheme from 'tailwindcss/defaultTheme';

export default {
  content: ['./src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      fontFamily: {
        sans: ['Inter', ...defaultTheme.fontFamily.sans],
      },
      colors: {
        // Grayscale base (Apple dark-mode inspired)
        'crucible': {
          'bg': '#09090b',       // zinc 950 — page background
          'surface': '#18181b',  // zinc 900 — panels
          'card': '#27272a',     // zinc 800 — cards, inputs
          'border': '#2e2e33',   // zinc 750 — subtle borders
          'text': '#fafafa',     // zinc 50 — headings
          'text-secondary': '#a1a1aa',  // zinc 400 — body text
          'text-tertiary': '#71717a',   // zinc 500 — hints
        },
        // Purple/Violet accent (primary actions, links, active states)
        'violet': {
          '400': '#a78bfa',
          '500': '#8b5cf6',
          '600': '#7c3aed',
          '700': '#6d28d9',
        },
        // Electric blue (focus rings, active indicators)
        'sky': {
          '400': '#38bdf8',
        },
        // Fuchsia (special highlights, gradient stops)
        'fuchsia': {
          '500': '#d946ef',
        },
        // Status (refined)
        'success': '#10b981',
        'warning': '#f59e0b',
        'error': '#ef4444',
      },
      animation: {
        'fade-in': 'fadeIn 0.5s ease-out forwards',
        'slide-up': 'slideUp 0.4s ease-out forwards',
        'scale-in': 'scaleIn 0.3s ease-out forwards',
        'glow': 'glow 2s ease-in-out infinite alternate',
      },
      keyframes: {
        fadeIn: {
          '0%': { opacity: '0', transform: 'translateY(12px)' },
          '100%': { opacity: '1', transform: 'translateY(0)' },
        },
        slideUp: {
          '0%': { opacity: '0', transform: 'translateY(24px)' },
          '100%': { opacity: '1', transform: 'translateY(0)' },
        },
        scaleIn: {
          '0%': { opacity: '0', transform: 'scale(0.95)' },
          '100%': { opacity: '1', transform: 'scale(1)' },
        },
        glow: {
          '0%': { boxShadow: '0 0 8px rgba(139, 92, 246, 0.15)' },
          '100%': { boxShadow: '0 0 20px rgba(139, 92, 246, 0.3)' },
        },
      },
    },
  },
  plugins: [],
} satisfies Config;
