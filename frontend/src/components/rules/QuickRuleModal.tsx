// Quick Rule Creation Modal for Index Plan page
// Opens when user clicks on a file without a parser to create a custom YAML rule

import { useState, useEffect, useMemo } from 'react'
import { Modal } from '@/components/ui/Modal'
import { Input } from '@/components/ui/Input'
import { Button } from '@/components/ui/Button'
import { useCreateProjectRule, useValidateYaml } from '@/hooks/useProjectRules'
import {
  SUPPORTED_LANGUAGES,
  STANDARD_RULE_TYPES,
  inferLanguageFromPattern,
  getLanguageDisplayName,
  getRuleTypeDisplayName,
} from '@/types/project-rule'
import { AlertCircle, CheckCircle2, Loader2 } from 'lucide-react'

interface QuickRuleModalProps {
  isOpen: boolean
  onClose: () => void
  projectId: string
  initialPattern: string
  initialLanguage?: string
  onRuleCreated: () => void
}

// Default YAML templates for each rule type
const YAML_TEMPLATES: Record<string, (lang: string) => string> = {
  definitions: (lang) => `id: ${lang}-definitions
language: ${lang}
rule:
  any:
    - kind: function_definition
    - kind: function_declaration
`,
  calls: (lang) => `id: ${lang}-calls
language: ${lang}
rule:
  kind: call_expression
`,
  imports: (lang) => `id: ${lang}-imports
language: ${lang}
rule:
  any:
    - kind: import_statement
    - kind: import_declaration
`,
}

export function QuickRuleModal({
  isOpen,
  onClose,
  projectId,
  initialPattern,
  initialLanguage,
  onRuleCreated,
}: QuickRuleModalProps) {
  // Form state
  const [filePattern, setFilePattern] = useState(initialPattern)
  const [language, setLanguage] = useState(initialLanguage || '')
  const [ruleType, setRuleType] = useState<string>('definitions')
  const [ruleName, setRuleName] = useState('')
  const [yamlContent, setYamlContent] = useState('')
  const [description, setDescription] = useState('')

  // Validation state
  const [validationError, setValidationError] = useState<string | null>(null)
  const [isValidating, setIsValidating] = useState(false)

  // Mutations
  const createRule = useCreateProjectRule(projectId)
  const validateYaml = useValidateYaml(projectId)

  // Reset form when modal opens with new initial values
  useEffect(() => {
    if (isOpen) {
      setFilePattern(initialPattern)
      const inferredLang = initialLanguage || inferLanguageFromPattern(initialPattern) || ''
      setLanguage(inferredLang)
      setRuleType('definitions')
      setRuleName(inferredLang ? `${inferredLang}-definitions` : '')
      setYamlContent(inferredLang ? YAML_TEMPLATES.definitions(inferredLang) : '')
      setDescription('')
      setValidationError(null)
    }
  }, [isOpen, initialPattern, initialLanguage])

  // Update YAML template when language or rule type changes
  useEffect(() => {
    if (language && ruleType && YAML_TEMPLATES[ruleType]) {
      setYamlContent(YAML_TEMPLATES[ruleType](language))
      setRuleName(`${language}-${ruleType}`)
    }
  }, [language, ruleType])

  // Validate YAML when content changes (debounced)
  useEffect(() => {
    if (!yamlContent || !language) {
      setValidationError(null)
      return
    }

    const timer = setTimeout(async () => {
      setIsValidating(true)
      try {
        const result = await validateYaml.mutateAsync({ yamlContent, language })
        if (result.valid) {
          setValidationError(null)
        } else {
          setValidationError(result.errors.join(', '))
        }
      } catch (err) {
        setValidationError(err instanceof Error ? err.message : 'Validation failed')
      } finally {
        setIsValidating(false)
      }
    }, 500)

    return () => clearTimeout(timer)
  }, [yamlContent, language])

  // Filter languages for autocomplete
  const filteredLanguages = useMemo(() => {
    if (!language) return [...SUPPORTED_LANGUAGES]
    const lower = language.toLowerCase()
    return SUPPORTED_LANGUAGES.filter((lang) =>
      lang.toLowerCase().includes(lower)
    )
  }, [language])

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault()

    if (!filePattern || !language || !ruleType || !yamlContent || !ruleName) {
      setValidationError('Please fill in all required fields')
      return
    }

    if (validationError) {
      return
    }

    try {
      await createRule.mutateAsync({
        rule_name: ruleName,
        language,
        file_pattern: filePattern,
        rule_type: ruleType,
        yaml_content: yamlContent,
        description: description || undefined,
        is_enabled: true,
      })

      onRuleCreated()
      onClose()
    } catch (err) {
      setValidationError(err instanceof Error ? err.message : 'Failed to create rule')
    }
  }

  return (
    <Modal
      open={isOpen}
      onOpenChange={(open) => !open && onClose()}
      title="Create Custom Rule"
      description="Create a YAML ast-grep rule for parsing files matching this pattern"
      className="max-w-2xl"
    >
      <form onSubmit={handleSubmit} className="space-y-4">
        {/* File Pattern */}
        <Input
          label="File Pattern"
          value={filePattern}
          onChange={(e) => setFilePattern(e.target.value)}
          placeholder="**/*.lua"
          helperText="Glob pattern to match files (e.g., **/*.lua, src/**/*.config.js)"
        />

        {/* Language and Rule Type Row */}
        <div className="grid grid-cols-2 gap-4">
          {/* Language */}
          <div>
            <label className="block text-sm font-medium text-gray-700 mb-1">
              Language
            </label>
            <div className="relative">
              <input
                type="text"
                value={language}
                onChange={(e) => setLanguage(e.target.value.toLowerCase())}
                list="language-options"
                placeholder="Select or type language"
                className="w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-blue-500"
              />
              <datalist id="language-options">
                {filteredLanguages.map((lang) => (
                  <option key={lang} value={lang}>
                    {getLanguageDisplayName(lang)}
                  </option>
                ))}
              </datalist>
            </div>
            <p className="mt-1 text-xs text-gray-500">
              Tree-sitter grammar language
            </p>
          </div>

          {/* Rule Type */}
          <div>
            <label className="block text-sm font-medium text-gray-700 mb-1">
              Rule Type
            </label>
            <select
              value={ruleType}
              onChange={(e) => setRuleType(e.target.value)}
              className="w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-blue-500"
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

        {/* Rule Name */}
        <Input
          label="Rule Name"
          value={ruleName}
          onChange={(e) => setRuleName(e.target.value)}
          placeholder="lua-definitions"
          helperText="Unique identifier for this rule"
        />

        {/* Description (optional) */}
        <Input
          label="Description (optional)"
          value={description}
          onChange={(e) => setDescription(e.target.value)}
          placeholder="Extracts function definitions from Lua files"
        />

        {/* YAML Content */}
        <div>
          <label className="block text-sm font-medium text-gray-700 mb-1">
            YAML Content
          </label>
          <textarea
            value={yamlContent}
            onChange={(e) => setYamlContent(e.target.value)}
            rows={10}
            placeholder="id: my-rule&#10;language: lua&#10;rule:&#10;  kind: function_definition"
            className="w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm font-mono text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-blue-500"
            spellCheck={false}
          />
        </div>

        {/* Validation Status */}
        <div className="flex items-center gap-2 text-sm">
          {isValidating ? (
            <>
              <Loader2 className="h-4 w-4 animate-spin text-gray-500" />
              <span className="text-gray-500">Validating...</span>
            </>
          ) : validationError ? (
            <>
              <AlertCircle className="h-4 w-4 text-red-500" />
              <span className="text-red-600">{validationError}</span>
            </>
          ) : yamlContent && language ? (
            <>
              <CheckCircle2 className="h-4 w-4 text-green-500" />
              <span className="text-green-600">Valid YAML</span>
            </>
          ) : null}
        </div>

        {/* Actions */}
        <div className="flex justify-end gap-3 pt-4 border-t">
          <Button
            type="button"
            variant="outline"
            onClick={onClose}
            disabled={createRule.isPending}
          >
            Cancel
          </Button>
          <Button
            type="submit"
            loading={createRule.isPending}
            disabled={!!validationError || isValidating || !yamlContent || !language}
          >
            Create Rule
          </Button>
        </div>
      </form>
    </Modal>
  )
}
