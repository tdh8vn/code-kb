// CustomRuleModal - Full-featured modal for creating/editing custom YAML rules
// Based on ProjectRulesEditor functionality

import { useState, useCallback, useEffect, useRef } from 'react'
import {
  Save,
  X,
  Play,
  AlertCircle,
  CheckCircle2,
  Loader2,
} from 'lucide-react'
import { Modal } from '@/components/ui/Modal'
import { Button } from '@/components/ui/Button'
import { projectRulesApi } from '@/services/api/project-rules'
import type {
  ProjectRule,
  TestProjectRuleResponse,
  ValidationResult,
} from '@/types/project-rule'
import {
  STANDARD_RULE_TYPES,
  getRuleTypeDisplayName,
  LANGUAGE_PATTERNS,
  inferLanguageFromPattern,
} from '@/types/project-rule'

interface EditingRule {
  id?: string
  rule_name: string
  description: string
  language: string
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
  lua: `function MyModule.myFunction(arg1, arg2)
    return arg1 + arg2
end

local function localFunction(x)
    return x * 2
end

function globalFunction()
    print("Hello")
end
`,
}

interface CustomRuleModalProps {
  isOpen: boolean
  onClose: () => void
  projectId: string
  /** Rule to edit, or undefined for new rule */
  rule?: ProjectRule
  /** Initial values for new rule */
  initialPattern?: string
  initialLanguage?: string
  onRuleSaved: () => void
}

export function CustomRuleModal({
  isOpen,
  onClose,
  projectId,
  rule,
  initialPattern,
  initialLanguage,
  onRuleSaved,
}: CustomRuleModalProps) {
  // Editing state
  const [editingRule, setEditingRule] = useState<EditingRule>(DEFAULT_RULE)
  const [isSaving, setIsSaving] = useState(false)
  const [error, setError] = useState<string | null>(null)

  // Validation state
  const [validation, setValidation] = useState<ValidationResult | null>(null)
  const [isValidating, setIsValidating] = useState(false)

  // Test state
  const [sampleCode, setSampleCode] = useState('')
  const [testResult, setTestResult] = useState<TestProjectRuleResponse | null>(null)
  const [isTesting, setIsTesting] = useState(false)

  // Ref for validation API
  const validateRef = useRef<typeof projectRulesApi.validate>(projectRulesApi.validate)

  // Initialize form when modal opens
  useEffect(() => {
    if (!isOpen) return

    if (rule) {
      // Editing existing rule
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
    } else {
      // Creating new rule
      const lang = initialLanguage || ''
      setEditingRule({
        ...DEFAULT_RULE,
        file_pattern: initialPattern || DEFAULT_RULE.file_pattern,
        language: lang,
        yaml_content: lang ? DEFAULT_RULE.yaml_content.replace(/python/g, lang) : DEFAULT_RULE.yaml_content,
      })
    }

    setValidation(null)
    setTestResult(null)
    setError(null)
  }, [isOpen, rule, initialPattern, initialLanguage])

  // Update sample code when language changes
  useEffect(() => {
    if (editingRule.language) {
      setSampleCode(SAMPLE_CODE_TEMPLATES[editingRule.language] || '')
    }
  }, [editingRule.language])

  // Validate YAML with debounce
  useEffect(() => {
    if (!editingRule.yaml_content || !editingRule.language) {
      setValidation(null)
      return
    }

    const timer = setTimeout(async () => {
      try {
        setIsValidating(true)
        const result = await validateRef.current(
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
  }, [projectId, editingRule.yaml_content, editingRule.language])

  const handleSave = useCallback(async () => {
    if (!validation?.valid) return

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
        await projectRulesApi.create(projectId, {
          rule_name: editingRule.rule_name,
          language: editingRule.language || undefined,
          file_pattern: editingRule.file_pattern || undefined,
          rule_type: editingRule.rule_type,
          yaml_content: editingRule.yaml_content,
          description: editingRule.description || undefined,
          is_enabled: editingRule.is_enabled,
          priority: editingRule.priority,
          overrides_builtin: editingRule.overrides_builtin,
        })
      }

      onRuleSaved()
      onClose()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to save rule')
    } finally {
      setIsSaving(false)
    }
  }, [editingRule, validation, projectId, onRuleSaved, onClose])

  const handleTest = useCallback(async () => {
    if (!editingRule.yaml_content || !editingRule.language || !sampleCode) return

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
  }, [editingRule, sampleCode, projectId])

  return (
    <Modal
      open={isOpen}
      onOpenChange={(open) => !open && onClose()}
      title={editingRule.id ? 'Edit Custom Rule' : 'New Custom Rule'}
      description="Define ast-grep YAML rules for code parsing"
      className="max-w-4xl"
    >
      <div className="space-y-4 mt-4">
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
                  language: editingRule.language || inferredLang || '',
                })
              }}
              className="w-full px-3 py-2 border rounded-md text-sm font-mono"
              placeholder="**/*.py, **/*.html, src/**/*.ts"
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
                      ? 'bg-purple-500 text-white'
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
        </div>

        <div className="grid grid-cols-2 gap-3">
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

        {/* Actions */}
        <div className="flex items-center justify-end gap-2 pt-4 border-t">
          <Button variant="outline" onClick={onClose}>
            <X className="h-4 w-4 mr-1" />
            Cancel
          </Button>
          <Button
            onClick={handleSave}
            disabled={isSaving || !validation?.valid}
            loading={isSaving}
          >
            <Save className="h-4 w-4 mr-1" />
            Save Rule
          </Button>
        </div>
      </div>
    </Modal>
  )
}
