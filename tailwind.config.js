/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  darkMode: 'class',
  theme: {
    extend: {
      colors: {
        background: '#0c0c0f',
        lightBg: '#f0f0f5',
        card: 'rgba(255, 255, 255, 0.07)',
        cardLight: 'rgba(255, 255, 255, 0.60)',
        primary: '#0A84FF',
        primaryHover: '#0070e0',
        success: '#30D158',
        warning: '#FF9F0A',
        danger: '#FF453A',
        textPrimary: '#f8fafc',
        textSecondary: '#94a3b8',
      },
      fontFamily: {
        sans: ['Inter', 'SF Pro', 'sans-serif'],
        mono: ['JetBrains Mono', 'monospace'],
      },
      boxShadow: {
        'glass': '0 4px 24px rgba(0, 0, 0, 0.25)',
      },
      borderRadius: {
        'glass': '18px',
      }
    },
  },
  plugins: [],
}
