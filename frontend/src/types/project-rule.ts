// Project Rules Types for YAML ast-grep rules management

export interface ProjectRule {
  id: string
  project_id: string
  rule_name: string
  rule_id: string
  description?: string
  language: string
  /** Glob pattern for matching files */
  file_pattern?: string
  rule_type: string
  yaml_content: string
  is_enabled: boolean
  priority: number
  overrides_builtin: boolean
  created_at: string
  updated_at: string
}

export interface CreateProjectRuleRequest {
  rule_name: string
  /** Target language - can be inferred from file_pattern if not provided */
  language?: string
  /** Glob pattern for matching files */
  file_pattern?: string
  rule_type: string
  yaml_content: string
  description?: string
  is_enabled?: boolean
  priority?: number
  overrides_builtin?: boolean
}

export interface UpdateProjectRuleRequest {
  rule_name?: string
  yaml_content?: string
  description?: string
  /** Glob pattern for matching files */
  file_pattern?: string
  is_enabled?: boolean
  priority?: number
  overrides_builtin?: boolean
}

export interface TestProjectRuleRequest {
  yaml_content: string
  language: string
  sample_code: string
}

export interface RuleTestMatch {
  line: number
  column: number
  end_line: number
  end_column: number
  matched_text: string
  captures: Record<string, string>
}

export interface TestProjectRuleResponse {
  success: boolean
  matches: RuleTestMatch[]
  match_count: number
  parse_time_ms: number
  error?: string
}

export interface ListProjectRulesQuery {
  language?: string
  rule_type?: string
  is_enabled?: boolean
}

export interface GroupedRulesResponse {
  languages: Record<string, LanguageRules>
  total_count: number
}

export interface LanguageRules {
  definitions: ProjectRule[]
  calls: ProjectRule[]
  imports: ProjectRule[]
  custom: ProjectRule[]
}

export interface ImportProjectRulesRequest {
  yaml_content: string
  rule_type: string
}

export interface ImportProjectRulesResult {
  imported: number
  skipped: number
  errors: ProjectRuleImportError[]
}

export interface ProjectRuleImportError {
  rule_index: number
  rule_id?: string
  message: string
}

export interface ValidationResult {
  valid: boolean
  rule_id?: string
  language?: string
  errors: string[]
  warnings: string[]
}

export interface BuiltinRuleInfo {
  id: string
  language: string
  rule_type: string
  yaml_content: string
  capture_variables: string[]
}

export interface ToggleProjectRuleRequest {
  is_enabled: boolean
}

// Supported languages for rules
export const SUPPORTED_LANGUAGES = [
  'python',
  'javascript',
  'typescript',
  'java',
  'kotlin',
  'rust',
  'go',
  'cpp',
  'c',
  'csharp',
  'ruby',
  'php',
  'swift',
  'scala',
  'bash',
  'html',
  'lua',
  'elixir',
  'haskell',
  'ocaml',
  'zig',
] as const

export type SupportedLanguage = typeof SUPPORTED_LANGUAGES[number]

// Standard rule types
export const STANDARD_RULE_TYPES = ['definitions', 'calls', 'imports'] as const

export type StandardRuleType = typeof STANDARD_RULE_TYPES[number]

// Helper to get language display name
export function getLanguageDisplayName(language: string): string {
  const displayNames: Record<string, string> = {
    python: 'Python',
    javascript: 'JavaScript',
    typescript: 'TypeScript',
    java: 'Java',
    kotlin: 'Kotlin',
    rust: 'Rust',
    go: 'Go',
    cpp: 'C++',
    c: 'C',
    csharp: 'C#',
    ruby: 'Ruby',
    php: 'PHP',
    swift: 'Swift',
    scala: 'Scala',
    bash: 'Bash',
    html: 'HTML',
    lua: 'Lua',
    elixir: 'Elixir',
    haskell: 'Haskell',
    ocaml: 'OCaml',
    zig: 'Zig',
  }
  return displayNames[language.toLowerCase()] || language
}

// Helper to get rule type display name
export function getRuleTypeDisplayName(ruleType: string): string {
  const displayNames: Record<string, string> = {
    definitions: 'Definitions',
    calls: 'Calls',
    imports: 'Imports',
  }
  return displayNames[ruleType.toLowerCase()] || ruleType
}

// Helper to get language color for UI
export function getLanguageColor(language: string): string {
  const colors: Record<string, string> = {
    python: 'bg-yellow-500',
    javascript: 'bg-yellow-400',
    typescript: 'bg-blue-500',
    java: 'bg-orange-500',
    kotlin: 'bg-purple-500',
    rust: 'bg-orange-600',
    go: 'bg-cyan-500',
    cpp: 'bg-blue-600',
    c: 'bg-blue-700',
    csharp: 'bg-purple-600',
    ruby: 'bg-red-500',
    php: 'bg-indigo-500',
    swift: 'bg-orange-400',
    scala: 'bg-red-600',
    bash: 'bg-green-600',
    html: 'bg-orange-500',
    lua: 'bg-blue-400',
    elixir: 'bg-purple-400',
    haskell: 'bg-purple-700',
    ocaml: 'bg-orange-400',
    zig: 'bg-amber-500',
  }
  return colors[language.toLowerCase()] || 'bg-gray-500'
}

// Common file patterns for each language
export const LANGUAGE_PATTERNS: Record<string, string> = {
  python: '**/*.py',
  javascript: '**/*.js',
  typescript: '**/*.{ts,tsx}',
  java: '**/*.java',
  kotlin: '**/*.{kt,kts}',
  rust: '**/*.rs',
  go: '**/*.go',
  cpp: '**/*.{cpp,cc,cxx,hpp,hxx}',
  c: '**/*.{c,h}',
  csharp: '**/*.cs',
  ruby: '**/*.rb',
  php: '**/*.php',
  swift: '**/*.swift',
  scala: '**/*.{scala,sc}',
  bash: '**/*.{sh,bash}',
  html: '**/*.{html,htm}',
  lua: '**/*.lua',
  elixir: '**/*.{ex,exs}',
  haskell: '**/*.{hs,lhs}',
  ocaml: '**/*.{ml,mli}',
  zig: '**/*.zig',
}

// Infer language from file pattern
export function inferLanguageFromPattern(pattern: string): string | null {
  const ext = pattern.split('.').pop()?.toLowerCase()
  if (!ext) return null

  const extToLang: Record<string, string> = {
    py: 'python',
    js: 'javascript',
    ts: 'typescript',
    tsx: 'typescript',
    java: 'java',
    kt: 'kotlin',
    kts: 'kotlin',
    rs: 'rust',
    go: 'go',
    cpp: 'cpp',
    cc: 'cpp',
    cxx: 'cpp',
    hpp: 'cpp',
    hxx: 'cpp',
    c: 'c',
    h: 'c',
    cs: 'csharp',
    rb: 'ruby',
    php: 'php',
    swift: 'swift',
    scala: 'scala',
    sc: 'scala',
    sh: 'bash',
    bash: 'bash',
    html: 'html',
    htm: 'html',
    lua: 'lua',
    ex: 'elixir',
    exs: 'elixir',
    hs: 'haskell',
    lhs: 'haskell',
    ml: 'ocaml',
    mli: 'ocaml',
    zig: 'zig',
  }

  // Handle patterns like **/*.{ts,tsx}
  const cleanExt = ext.replace(/[{}]/g, '').split(',')[0]
  return extToLang[cleanExt] || null
}

// Get pattern suggestions based on partial input
export function getPatternSuggestions(input: string): string[] {
  if (!input) {
    return Object.values(LANGUAGE_PATTERNS)
  }

  const suggestions: string[] = []

  // If input looks like a path prefix
  if (input.includes('/') || input.startsWith('src') || input.startsWith('lib')) {
    for (const pattern of Object.values(LANGUAGE_PATTERNS)) {
      suggestions.push(`${input}/${pattern.replace('**/', '')}`)
    }
  }

  // Filter existing patterns that match
  for (const pattern of Object.values(LANGUAGE_PATTERNS)) {
    if (pattern.includes(input)) {
      suggestions.push(pattern)
    }
  }

  return [...new Set(suggestions)].slice(0, 8)
}
