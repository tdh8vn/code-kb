// ProjectRulesEditor - Main editor component for YAML ast-grep rules management
// Features: YAML Editor with syntax highlighting, real-time validation, test preview

import { useState, useCallback, useEffect } from 'react'
import {
  Plus,
  Trash2,
  Edit2,
  Save,
  X,
  ToggleLeft,
  ToggleRight,
  Play,
  AlertCircle,
  CheckCircle2,
  Loader2,
  FileCode,
  ChevronDown,
  ChevronRight,
} from 'lucide-react'
import { Button } from '@/components/ui/Button'
import { projectRulesApi } from '@/services/api/project-rules'
import type {
  ProjectRule,
  CreateProjectRuleRequest,
  TestProjectRuleResponse,
  ValidationResult,
  BuiltinRuleInfo,
} from '@/types/project-rule'
import {
  STANDARD_RULE_TYPES,
  getLanguageDisplayName,
  getRuleTypeDisplayName,
  getLanguageColor,
  LANGUAGE_PATTERNS,
  inferLanguageFromPattern,
} from '@/types/project-rule'

interface ProjectRulesEditorProps {
  projectId: string
  onRulesChange?: () => void
}

interface EditingRule {
  id?: string
  rule_name: string
  description: string
  language: string
  /** Glob pattern for matching files */
  file_pattern: string
  rule_type: string
  yaml_content: string
  is_enabled: boolean
  priority: number
  overrides_builtin: boolean
}

const DEFAULT_RULE: EditingRule = {
  rule_name: '',
  description: '',
  language: '',
  file_pattern: '**/*.py',
  rule_type: 'definitions',
  yaml_content: `id: my-custom-rule
language: python

rule:
  kind: function_definition
  has:
    field: name
    pattern: $FUNC_NAME
`,
  is_enabled: true,
  priority: 0,
  overrides_builtin: false,
}

// Sample code templates for testing
const SAMPLE_CODE_TEMPLATES: Record<string, string> = {
  python: `class MyClass:
    def my_method(self, arg1, arg2):
        return arg1 + arg2

def standalone_function(x, y):
    """A simple function"""
    return x * y

async def async_handler(request):
    pass
`,
  javascript: `class MyClass {
  constructor(name) {
    this.name = name;
  }

  myMethod(arg1, arg2) {
    return arg1 + arg2;
  }
}

function standaloneFunction(x, y) {
  return x * y;
}

const arrowFunc = (a, b) => a + b;
`,
  typescript: `interface MyInterface {
  name: string;
  getValue(): number;
}

class MyClass implements MyInterface {
  name: string;

  constructor(name: string) {
    this.name = name;
  }

  getValue(): number {
    return 42;
  }
}

function genericFunction<T>(arg: T): T {
  return arg;
}
`,
  java: `public class MyClass {
    private String name;

    public MyClass(String name) {
        this.name = name;
    }

    public int myMethod(int arg1, int arg2) {
        return arg1 + arg2;
    }

    public static void main(String[] args) {
        System.out.println("Hello");
    }
}
`,
  rust: `struct MyStruct {
    name: String,
    value: i32,
}

impl MyStruct {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            value: 0,
        }
    }

    fn my_method(&self, arg: i32) -> i32 {
        self.value + arg
    }
}

fn standalone_function(x: i32, y: i32) -> i32 {
    x * y
}
`,
  go: `package main

type MyStruct struct {
    Name  string
    Value int
}

func NewMyStruct(name string) *MyStruct {
    return &MyStruct{Name: name}
}

func (m *MyStruct) MyMethod(arg int) int {
    return m.Value + arg
}

func standaloneFunction(x, y int) int {
    return x * y
}
`,
}

export function ProjectRulesEditor({ projectId, onRulesChange }: ProjectRulesEditorProps) {
  // State
  const [rules, setRules] = useState<ProjectRule[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [editingRule, setEditingRule] = useState<EditingRule | null>(null)
  const [isSaving, setIsSaving] = useState(false)

  // Builtin rules reference
  const [builtinRules, setBuiltinRules] = useState<BuiltinRuleInfo[]>([])
  const [showBuiltinRules, setShowBuiltinRules] = useState(false)

  // Validation state
  const [validation, setValidation] = useState<ValidationResult | null>(null)
  const [isValidating, setIsValidating] = useState(false)

  // Test state
  const [sampleCode, setSampleCode] = useState('')
  const [testResult, setTestResult] = useState<TestProjectRuleResponse | null>(null)
  const [isTesting, setIsTesting] = useState(false)

  // Collapsed languages
  const [collapsedLanguages, setCollapsedLanguages] = useState<Set<string>>(new Set())

  // Load rules
  const loadRules = useCallback(async () => {
    try {
      setIsLoading(true)
      setError(null)
      const data = await projectRulesApi.list(projectId)
      setRules(data)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load rules')
    } finally {
      setIsLoading(false)
    }
  }, [projectId])

  // Load builtin rules
  const loadBuiltinRules = useCallback(async () => {
    try {
      const data = await projectRulesApi.listBuiltin()
      setBuiltinRules(data)
    } catch (err) {
      console.error('Failed to load builtin rules:', err)
    }
  }, [])

  useEffect(() => {
    loadRules()
    loadBuiltinRules()
  }, [loadRules, loadBuiltinRules])

  // Update sample code when language changes
  useEffect(() => {
    if (editingRule?.language) {
      setSampleCode(SAMPLE_CODE_TEMPLATES[editingRule.language] || '')
    }
  }, [editingRule?.language])

  // Validate YAML with debounce
  useEffect(() => {
    if (!editingRule?.yaml_content || !editingRule?.language) {
      setValidation(null)
      return
    }

    const timer = setTimeout(async () => {
      try {
        setIsValidating(true)
        const result = await projectRulesApi.validate(
          projectId,
          editingRule.yaml_content,
          editingRule.language
        )
        setValidation(result)
      } catch (err) {
        console.error('Validation error:', err)
      } finally {
        setIsValidating(false)
      }
    }, 500)

    return () => clearTimeout(timer)
  }, [projectId, editingRule?.yaml_content, editingRule?.language])

  // Handlers
  const handleCreateNew = () => {
    setEditingRule({ ...DEFAULT_RULE })
    setTestResult(null)
    setValidation(null)
  }

  const handleEdit = (rule: ProjectRule) => {
    setEditingRule({
      id: rule.id,
      rule_name: rule.rule_name,
      description: rule.description || '',
      language: rule.language,
      file_pattern: rule.file_pattern || LANGUAGE_PATTERNS[rule.language] || '**/*',
      rule_type: rule.rule_type,
      yaml_content: rule.yaml_content,
      is_enabled: rule.is_enabled,
      priority: rule.priority,
      overrides_builtin: rule.overrides_builtin,
    })
    setTestResult(null)
    setValidation(null)
  }

  const handleCancel = () => {
    setEditingRule(null)
    setTestResult(null)
    setValidation(null)
  }

  const handleSave = async () => {
    if (!editingRule || !validation?.valid) return

    try {
      setIsSaving(true)
      setError(null)

      if (editingRule.id) {
        // Update existing
        await projectRulesApi.update(projectId, editingRule.id, {
          rule_name: editingRule.rule_name,
          yaml_content: editingRule.yaml_content,
          description: editingRule.description || undefined,
          file_pattern: editingRule.file_pattern || undefined,
          is_enabled: editingRule.is_enabled,
          priority: editingRule.priority,
          overrides_builtin: editingRule.overrides_builtin,
        })
      } else {
        // Create new
        const request: CreateProjectRuleRequest = {
          rule_name: editingRule.rule_name,
          language: editingRule.language || undefined,
          file_pattern: editingRule.file_pattern || undefined,
          rule_type: editingRule.rule_type,
          yaml_content: editingRule.yaml_content,
          description: editingRule.description || undefined,
          is_enabled: editingRule.is_enabled,
          priority: editingRule.priority,
          overrides_builtin: editingRule.overrides_builtin,
        }
        await projectRulesApi.create(projectId, request)
      }

      await loadRules()
      setEditingRule(null)
      onRulesChange?.()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to save rule')
    } finally {
      setIsSaving(false)
    }
  }

  const handleDelete = async (ruleId: string) => {
    if (!confirm('Are you sure you want to delete this rule?')) return

    try {
      await projectRulesApi.delete(projectId, ruleId)
      await loadRules()
      onRulesChange?.()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to delete rule')
    }
  }

  const handleToggle = async (rule: ProjectRule) => {
    try {
      await projectRulesApi.toggle(projectId, rule.id, {
        is_enabled: !rule.is_enabled,
      })
      await loadRules()
      onRulesChange?.()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to toggle rule')
    }
  }

  const handleTest = async () => {
    if (!editingRule?.yaml_content || !editingRule?.language || !sampleCode) return

    try {
      setIsTesting(true)
      setTestResult(null)

      const result = await projectRulesApi.test(projectId, {
        yaml_content: editingRule.yaml_content,
        language: editingRule.language,
        sample_code: sampleCode,
      })

      setTestResult(result)
    } catch (err) {
      setTestResult({
        success: false,
        matches: [],
        match_count: 0,
        parse_time_ms: 0,
        error: err instanceof Error ? err.message : 'Test failed',
      })
    } finally {
      setIsTesting(false)
    }
  }

  const handleCopyBuiltinRule = (builtin: BuiltinRuleInfo) => {
    setEditingRule({
      ...DEFAULT_RULE,
      language: builtin.language,
      rule_type: builtin.rule_type,
      rule_name: `${builtin.id}-custom`,
      yaml_content: builtin.yaml_content,
      overrides_builtin: true,
    })
    setShowBuiltinRules(false)
  }

  const toggleLanguageCollapse = (lang: string) => {
    setCollapsedLanguages((prev) => {
      const next = new Set(prev)
      if (next.has(lang)) {
        next.delete(lang)
      } else {
        next.add(lang)
      }
      return next
    })
  }

  // Group rules by language
  const rulesByLanguage = rules.reduce(
    (acc, rule) => {
      const lang = rule.language.toLowerCase()
      if (!acc[lang]) acc[lang] = []
      acc[lang].push(rule)
      return acc
    },
    {} as Record<string, ProjectRule[]>
  )

  // Render
  if (isLoading) {
    return (
      <div className="flex items-center justify-center p-8">
        <Loader2 className="h-6 w-6 animate-spin text-blue-500" />
        <span className="ml-2">Loading rules...</span>
      </div>
    )
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h3 className="text-lg font-semibold">YAML Parsing Rules</h3>
          <p className="text-sm text-gray-500">
            Define custom ast-grep rules for code parsing
          </p>
        </div>
        <div className="flex gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => setShowBuiltinRules(!showBuiltinRules)}
          >
            <FileCode className="h-4 w-4 mr-1" />
            Builtin Rules
          </Button>
          <Button onClick={handleCreateNew} size="sm">
            <Plus className="h-4 w-4 mr-1" />
            New Rule
          </Button>
        </div>
      </div>

      {/* Error display */}
      {error && (
        <div className="bg-red-50 border border-red-200 rounded-md p-3 flex items-center gap-2">
          <AlertCircle className="h-4 w-4 text-red-500" />
          <span className="text-red-700 text-sm">{error}</span>
          <button onClick={() => setError(null)} className="ml-auto">
            <X className="h-4 w-4 text-red-500" />
          </button>
        </div>
      )}

      {/* Main content */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        {/* Left: Rules List */}
        <div className="border rounded-lg p-4 bg-white max-h-[600px] overflow-y-auto">
          <h4 className="font-medium mb-3">Project Rules ({rules.length})</h4>

          {rules.length === 0 ? (
            <p className="text-gray-500 text-sm text-center py-8">
              No rules defined yet. Click "New Rule" to create one.
            </p>
          ) : (
            <div className="space-y-2">
              {Object.entries(rulesByLanguage).map(([lang, langRules]) => (
                <div key={lang} className="border rounded-md">
                  <button
                    onClick={() => toggleLanguageCollapse(lang)}
                    className="w-full flex items-center justify-between p-2 hover:bg-gray-50"
                  >
                    <div className="flex items-center gap-2">
                      {collapsedLanguages.has(lang) ? (
                        <ChevronRight className="h-4 w-4" />
                      ) : (
                        <ChevronDown className="h-4 w-4" />
                      )}
                      <span
                        className={`px-2 py-0.5 rounded text-xs text-white ${getLanguageColor(lang)}`}
                      >
                        {getLanguageDisplayName(lang)}
                      </span>
                      <span className="text-sm text-gray-500">
                        ({langRules.length} rules)
                      </span>
                    </div>
                  </button>

                  {!collapsedLanguages.has(lang) && (
                    <div className="border-t divide-y">
                      {langRules.map((rule) => (
                        <div
                          key={rule.id}
                          className={`p-2 flex items-center justify-between hover:bg-gray-50 ${
                            !rule.is_enabled ? 'opacity-50' : ''
                          }`}
                        >
                          <div className="flex-1 min-w-0">
                            <div className="flex items-center gap-2">
                              <span className="font-medium text-sm truncate">
                                {rule.rule_name}
                              </span>
                              <span className="text-xs px-1.5 py-0.5 bg-gray-100 rounded">
                                {getRuleTypeDisplayName(rule.rule_type)}
                              </span>
                            </div>
                            {rule.description && (
                              <p className="text-xs text-gray-500 truncate">
                                {rule.description}
                              </p>
                            )}
                          </div>
                          <div className="flex items-center gap-1 ml-2">
                            <button
                              onClick={() => handleToggle(rule)}
                              className="p-1 hover:bg-gray-200 rounded"
                              title={rule.is_enabled ? 'Disable' : 'Enable'}
                            >
                              {rule.is_enabled ? (
                                <ToggleRight className="h-4 w-4 text-green-500" />
                              ) : (
                                <ToggleLeft className="h-4 w-4 text-gray-400" />
                              )}
                            </button>
                            <button
                              onClick={() => handleEdit(rule)}
                              className="p-1 hover:bg-gray-200 rounded"
                              title="Edit"
                            >
                              <Edit2 className="h-4 w-4 text-blue-500" />
                            </button>
                            <button
                              onClick={() => handleDelete(rule.id)}
                              className="p-1 hover:bg-gray-200 rounded"
                              title="Delete"
                            >
                              <Trash2 className="h-4 w-4 text-red-500" />
                            </button>
                          </div>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Right: Editor Panel */}
        <div className="border rounded-lg p-4 bg-white">
          {editingRule ? (
            <div className="space-y-4">
              {/* Editor Header */}
              <div className="flex items-center justify-between">
                <h4 className="font-medium">
                  {editingRule.id ? 'Edit Rule' : 'New Rule'}
                </h4>
                <div className="flex gap-2">
                  <Button variant="outline" size="sm" onClick={handleCancel}>
                    <X className="h-4 w-4 mr-1" />
                    Cancel
                  </Button>
                  <Button
                    size="sm"
                    onClick={handleSave}
                    disabled={isSaving || !validation?.valid}
                  >
                    {isSaving ? (
                      <Loader2 className="h-4 w-4 mr-1 animate-spin" />
                    ) : (
                      <Save className="h-4 w-4 mr-1" />
                    )}
                    Save
                  </Button>
                </div>
              </div>

              {/* Form Fields */}
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="block text-sm font-medium mb-1">Rule Name</label>
                  <input
                    type="text"
                    value={editingRule.rule_name}
                    onChange={(e) =>
                      setEditingRule({ ...editingRule, rule_name: e.target.value })
                    }
                    className="w-full px-3 py-2 border rounded-md text-sm"
                    placeholder="my-custom-rule"
                  />
                </div>
                <div>
                  <label className="block text-sm font-medium mb-1">
                    File Pattern
                    <span className="text-gray-500 font-normal ml-1">(glob)</span>
                  </label>
                  <input
                    type="text"
                    value={editingRule.file_pattern}
                    onChange={(e) => {
                      const pattern = e.target.value
                      const inferredLang = inferLanguageFromPattern(pattern)
                      setEditingRule({
                        ...editingRule,
                        file_pattern: pattern,
                        // Auto-fill language if detected and currently empty
                        language: editingRule.language || inferredLang || '',
                      })
                    }}
                    className="w-full px-3 py-2 border rounded-md text-sm font-mono"
                    placeholder="**/*.py, **/*.html, **/*.vue, src/**/*.ts"
                  />
                  <div className="mt-1 flex flex-wrap gap-1">
                    {Object.entries(LANGUAGE_PATTERNS).slice(0, 6).map(([lang, pattern]) => (
                      <button
                        key={lang}
                        type="button"
                        onClick={() => {
                          setEditingRule({
                            ...editingRule,
                            file_pattern: pattern,
                            language: lang,
                          })
                        }}
                        className={`text-xs px-2 py-0.5 rounded ${
                          editingRule.file_pattern === pattern
                            ? 'bg-blue-500 text-white'
                            : 'bg-gray-100 text-gray-600 hover:bg-gray-200'
                        }`}
                      >
                        {pattern}
                      </button>
                    ))}
                  </div>
                </div>
                <div>
                  <label className="block text-sm font-medium mb-1">
                    Tree-sitter Language
                    <span className="text-gray-500 font-normal ml-1">(grammar)</span>
                  </label>
                  <input
                    type="text"
                    value={editingRule.language}
                    onChange={(e) =>
                      setEditingRule({ ...editingRule, language: e.target.value.toLowerCase() })
                    }
                    className="w-full px-3 py-2 border rounded-md text-sm font-mono"
                    placeholder="python, html, vue, sql, css..."
                    list="tree-sitter-languages"
                  />
                  <datalist id="tree-sitter-languages">
                    {/* Supported Tree-sitter languages in this project */}
                    <option value="python" />
                    <option value="javascript" />
                    <option value="typescript" />
                    <option value="java" />
                    <option value="rust" />
                    <option value="go" />
                    <option value="cpp" />
                    <option value="c" />
                    <option value="csharp" />
                    <option value="ruby" />
                    <option value="php" />
                    <option value="swift" />
                    <option value="kotlin" />
                    <option value="scala" />
                    <option value="bash" />
                    <option value="html" />
                    <option value="lua" />
                    <option value="elixir" />
                    <option value="haskell" />
                    <option value="ocaml" />
                    <option value="zig" />
                  </datalist>
                  <p className="text-xs text-gray-500 mt-1">
                    Enter any Tree-sitter supported language. This determines the AST grammar used for parsing.
                  </p>
                </div>
                <div>
                  <label className="block text-sm font-medium mb-1">Rule Type</label>
                  <select
                    value={editingRule.rule_type}
                    onChange={(e) =>
                      setEditingRule({ ...editingRule, rule_type: e.target.value })
                    }
                    className="w-full px-3 py-2 border rounded-md text-sm"
                  >
                    {STANDARD_RULE_TYPES.map((type) => (
                      <option key={type} value={type}>
                        {getRuleTypeDisplayName(type)}
                      </option>
                    ))}
                    <option value="custom">Custom</option>
                  </select>
                </div>
                <div>
                  <label className="block text-sm font-medium mb-1">Priority</label>
                  <input
                    type="number"
                    value={editingRule.priority}
                    onChange={(e) =>
                      setEditingRule({
                        ...editingRule,
                        priority: parseInt(e.target.value) || 0,
                      })
                    }
                    className="w-full px-3 py-2 border rounded-md text-sm"
                  />
                </div>
              </div>

              <div>
                <label className="block text-sm font-medium mb-1">Description</label>
                <input
                  type="text"
                  value={editingRule.description}
                  onChange={(e) =>
                    setEditingRule({ ...editingRule, description: e.target.value })
                  }
                  className="w-full px-3 py-2 border rounded-md text-sm"
                  placeholder="Optional description..."
                />
              </div>

              {/* YAML Editor */}
              <div>
                <div className="flex items-center justify-between mb-1">
                  <label className="block text-sm font-medium">YAML Content</label>
                  <div className="flex items-center gap-2">
                    {isValidating && (
                      <Loader2 className="h-4 w-4 animate-spin text-gray-400" />
                    )}
                    {validation && (
                      <span
                        className={`text-xs flex items-center gap-1 ${
                          validation.valid ? 'text-green-600' : 'text-red-600'
                        }`}
                      >
                        {validation.valid ? (
                          <>
                            <CheckCircle2 className="h-3 w-3" />
                            Valid
                          </>
                        ) : (
                          <>
                            <AlertCircle className="h-3 w-3" />
                            Invalid
                          </>
                        )}
                      </span>
                    )}
                  </div>
                </div>
                <textarea
                  value={editingRule.yaml_content}
                  onChange={(e) =>
                    setEditingRule({ ...editingRule, yaml_content: e.target.value })
                  }
                  className="w-full h-48 px-3 py-2 border rounded-md text-sm font-mono"
                  placeholder="Enter YAML rule content..."
                />
                {validation && !validation.valid && (
                  <div className="mt-1 text-xs text-red-600">
                    {validation.errors.join(', ')}
                  </div>
                )}
                {validation?.warnings && validation.warnings.length > 0 && (
                  <div className="mt-1 text-xs text-yellow-600">
                    {validation.warnings.join(', ')}
                  </div>
                )}
              </div>

              {/* Test Panel */}
              <div className="border-t pt-4">
                <div className="flex items-center justify-between mb-2">
                  <label className="block text-sm font-medium">Test Sample Code</label>
                  <Button
                    size="sm"
                    variant="outline"
                    onClick={handleTest}
                    disabled={isTesting || !validation?.valid}
                  >
                    {isTesting ? (
                      <Loader2 className="h-4 w-4 mr-1 animate-spin" />
                    ) : (
                      <Play className="h-4 w-4 mr-1" />
                    )}
                    Run Test
                  </Button>
                </div>
                <textarea
                  value={sampleCode}
                  onChange={(e) => setSampleCode(e.target.value)}
                  className="w-full h-32 px-3 py-2 border rounded-md text-sm font-mono"
                  placeholder="Enter sample code to test the rule..."
                />

                {/* Test Results */}
                {testResult && (
                  <div
                    className={`mt-2 p-3 rounded-md text-sm ${
                      testResult.success
                        ? 'bg-green-50 border border-green-200'
                        : 'bg-red-50 border border-red-200'
                    }`}
                  >
                    {testResult.success ? (
                      <div>
                        <div className="font-medium text-green-700 mb-1">
                          {testResult.match_count} match(es) found
                          <span className="text-xs ml-2 text-gray-500">
                            ({testResult.parse_time_ms}ms)
                          </span>
                        </div>
                        {testResult.matches.map((match, idx) => (
                          <div
                            key={idx}
                            className="mt-2 p-2 bg-white rounded border text-xs"
                          >
                            <div className="text-gray-500">
                              Line {match.line}:{match.column}
                            </div>
                            <code className="block mt-1 text-gray-800">
                              {match.matched_text}
                            </code>
                            {Object.keys(match.captures).length > 0 && (
                              <div className="mt-1 text-gray-600">
                                Captures:{' '}
                                {Object.entries(match.captures)
                                  .map(([k, v]) => `${k}="${v}"`)
                                  .join(', ')}
                              </div>
                            )}
                          </div>
                        ))}
                      </div>
                    ) : (
                      <div className="text-red-700">
                        <span className="font-medium">Error:</span>{' '}
                        {testResult.error || 'Test failed'}
                      </div>
                    )}
                  </div>
                )}
              </div>
            </div>
          ) : (
            <div className="text-center py-12 text-gray-500">
              <FileCode className="h-12 w-12 mx-auto mb-3 text-gray-300" />
              <p>Select a rule to edit or create a new one</p>
            </div>
          )}
        </div>
      </div>

      {/* Builtin Rules Reference Panel */}
      {showBuiltinRules && (
        <div className="border rounded-lg p-4 bg-gray-50">
          <div className="flex items-center justify-between mb-3">
            <h4 className="font-medium">Builtin Rules Reference</h4>
            <button onClick={() => setShowBuiltinRules(false)}>
              <X className="h-4 w-4" />
            </button>
          </div>
          <p className="text-sm text-gray-500 mb-3">
            Click on a rule to use it as a template for your custom rule.
          </p>
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-2 max-h-64 overflow-y-auto">
            {builtinRules.map((rule) => (
              <button
                key={`${rule.language}-${rule.id}`}
                onClick={() => handleCopyBuiltinRule(rule)}
                className="text-left p-2 border rounded bg-white hover:bg-blue-50 text-sm"
              >
                <div className="flex items-center gap-2">
                  <span
                    className={`px-1.5 py-0.5 rounded text-xs text-white ${getLanguageColor(rule.language)}`}
                  >
                    {rule.language}
                  </span>
                  <span className="font-medium truncate">{rule.id}</span>
                </div>
                <div className="text-xs text-gray-500 mt-1">
                  Type: {rule.rule_type}
                </div>
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  )
}
