// Shared language constants for UI components

// Language icons mapping (short abbreviations)
export const LANGUAGE_ICONS: Record<string, string> = {
  python: 'py',
  javascript: 'js',
  typescript: 'ts',
  java: 'java',
  rust: 'rs',
  go: 'go',
  cpp: 'cpp',
  c: 'c',
  csharp: 'cs',
  ruby: 'rb',
  php: 'php',
  swift: 'swift',
  kotlin: 'kt',
  lua: 'lua',
  elixir: 'ex',
  haskell: 'hs',
  ocaml: 'ml',
  zig: 'zig',
  scala: 'scala',
  clojure: 'clj',
  dart: 'dart',
  r: 'r',
  julia: 'jl',
  perl: 'pl',
  groovy: 'groovy',
}

// Language colors for badges (Tailwind classes)
export const LANGUAGE_COLORS: Record<string, string> = {
  python: 'bg-blue-100 text-blue-800',
  javascript: 'bg-yellow-100 text-yellow-800',
  typescript: 'bg-blue-100 text-blue-700',
  java: 'bg-orange-100 text-orange-800',
  rust: 'bg-orange-100 text-orange-700',
  go: 'bg-cyan-100 text-cyan-800',
  cpp: 'bg-purple-100 text-purple-800',
  c: 'bg-gray-100 text-gray-800',
  csharp: 'bg-green-100 text-green-800',
  ruby: 'bg-red-100 text-red-800',
  php: 'bg-indigo-100 text-indigo-800',
  lua: 'bg-blue-100 text-blue-600',
  elixir: 'bg-purple-100 text-purple-600',
  haskell: 'bg-purple-100 text-purple-700',
  ocaml: 'bg-orange-100 text-orange-600',
  zig: 'bg-amber-100 text-amber-700',
  swift: 'bg-orange-100 text-orange-600',
  kotlin: 'bg-purple-100 text-purple-700',
  scala: 'bg-red-100 text-red-700',
  clojure: 'bg-green-100 text-green-700',
  dart: 'bg-cyan-100 text-cyan-700',
  r: 'bg-blue-100 text-blue-600',
  julia: 'bg-purple-100 text-purple-600',
  perl: 'bg-blue-100 text-blue-700',
  groovy: 'bg-blue-100 text-blue-600',
}

// Get language icon with fallback
export function getLanguageIcon(language: string): string {
  return LANGUAGE_ICONS[language.toLowerCase()] || language.slice(0, 3)
}

// Get language color classes with fallback
export function getLanguageColorClasses(language: string): string {
  return LANGUAGE_COLORS[language.toLowerCase()] || 'bg-gray-100 text-gray-600'
}
