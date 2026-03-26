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
        'ofin-primary': '#3B82F6',
        'ofin-secondary': '#10B981',
        'ofin-accent': '#F59E0B',
      }
    },
  },
  plugins: [],
}