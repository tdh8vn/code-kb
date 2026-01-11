// Custom Rules Tab component for Parser Config Panel
// Displays list of custom YAML rules with modal editing

import { useState, useCallback } from 'react'
import { useDebouncedHover } from '@/hooks/useDebounce'
import {
  ChevronRight,
  ChevronDown,
  Plus,
  Trash2,
  Edit2,
  Loader2,
  FileCode2,
  ToggleLeft,
  ToggleRight,
} from 'lucide-react'
import {
  useProjectRules,
  useDeleteProjectRule,
  useToggleProjectRule,
} from '@/hooks/useProjectRules'
import type { ProjectRule } from '@/types/project-rule'
import {
  getLanguageDisplayName,
  getRuleTypeDisplayName,
  getLanguageColor,
} from '@/types/project-rule'
import { Button } from '@/components/ui'
import { CustomRuleModal } from '@/components/rules/CustomRuleModal'

interface CustomRulesTabProps {
  projectId: string
  /** Called when hovering over a rule - pass pattern for highlighting */
  onRuleHover: (patterns: string[] | null) => void
  /** Called when rules are created/updated/deleted */
  onRulesChange: () => void
}

export function CustomRulesTab({
  projectId,
  onRuleHover,
  onRulesChange,
}: CustomRulesTabProps) {
  // Fetch rules
  const { data: rules = [], isLoading } = useProjectRules(projectId)

  // Mutations
  const deleteRule = useDeleteProjectRule(projectId)
  const toggleRule = useToggleProjectRule(projectId)

  // Modal state
  const [isModalOpen, setIsModalOpen] = useState(false)
  const [editingRule, setEditingRule] = useState<ProjectRule | undefined>(undefined)

  // Collapsed languages state
  const [collapsedLanguages, setCollapsedLanguages] = useState<Set<string>>(new Set())

  // Debounced hover handlers for performance optimization
  const { handleMouseEnter: handlePatternHover, handleMouseLeave: handlePatternLeave } = useDebouncedHover<string[] | null>(
    onRuleHover,
    100 // 100ms delay before triggering highlight
  )

  const handleRuleMouseEnter = useCallback((rule: ProjectRule) => {
    if (rule.file_pattern) {
      handlePatternHover([rule.file_pattern])
    }
  }, [handlePatternHover])

  const handleRuleMouseLeave = useCallback(() => {
    handlePatternLeave()
  }, [handlePatternLeave])

  const handleAddNew = useCallback(() => {
    setEditingRule(undefined)
    setIsModalOpen(true)
  }, [])

  const handleEdit = useCallback((rule: ProjectRule) => {
    setEditingRule(rule)
    setIsModalOpen(true)
  }, [])

  const handleCloseModal = useCallback(() => {
    setIsModalOpen(false)
    setEditingRule(undefined)
  }, [])

  const handleRuleSaved = useCallback(() => {
    onRulesChange()
  }, [onRulesChange])

  const handleDelete = useCallback(async (ruleId: string) => {
    if (!confirm('Are you sure you want to delete this rule?')) return
    try {
      await deleteRule.mutateAsync(ruleId)
      onRulesChange()
    } catch (err) {
      console.error('Failed to delete rule:', err)
    }
  }, [deleteRule, onRulesChange])

  const handleToggle = useCallback(async (rule: ProjectRule) => {
    try {
      await toggleRule.mutateAsync({ ruleId: rule.id, data: { is_enabled: !rule.is_enabled } })
      onRulesChange()
    } catch (err) {
      console.error('Failed to toggle rule:', err)
    }
  }, [toggleRule, onRulesChange])

  const toggleLanguageCollapse = useCallback((lang: string) => {
    setCollapsedLanguages((prev) => {
      const next = new Set(prev)
      if (next.has(lang)) {
        next.delete(lang)
      } else {
        next.add(lang)
      }
      return next
    })
  }, [])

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

  if (isLoading) {
    return (
      <div className="flex items-center justify-center py-8">
        <Loader2 className="h-6 w-6 animate-spin text-gray-400" />
      </div>
    )
  }

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
        <div className="flex items-center gap-2">
          <FileCode2 className="h-4 w-4 text-purple-600" />
          <span className="text-sm font-medium text-gray-700">
            Custom Rules ({rules.length})
          </span>
        </div>
        <Button
          size="sm"
          variant="outline"
          onClick={handleAddNew}
        >
          <Plus className="h-3 w-3 mr-1" />
          Add Rule
        </Button>
      </div>

      {/* Rules list */}
      <div className="flex-1 overflow-y-auto">
        {rules.length === 0 ? (
          <div className="px-4 py-8 text-center text-gray-500">
            <FileCode2 className="h-8 w-8 mx-auto mb-2 text-gray-300" />
            <p className="text-sm">No custom rules yet</p>
            <p className="text-xs mt-1">Click "Add Rule" to create one</p>
          </div>
        ) : (
          <div className="divide-y divide-gray-200">
            {Object.entries(rulesByLanguage).map(([lang, langRules]) => (
              <div key={lang}>
                {/* Language header */}
                <button
                  onClick={() => toggleLanguageCollapse(lang)}
                  className="w-full flex items-center justify-between px-4 py-2 hover:bg-gray-50"
                >
                  <div className="flex items-center gap-2">
                    {collapsedLanguages.has(lang) ? (
                      <ChevronRight className="h-4 w-4 text-gray-400" />
                    ) : (
                      <ChevronDown className="h-4 w-4 text-gray-400" />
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

                {/* Rules in this language */}
                {!collapsedLanguages.has(lang) && (
                  <div className="divide-y divide-gray-100">
                    {langRules.map((rule) => (
                      <div
                        key={rule.id}
                        className={`px-4 py-2 pl-10 flex items-center justify-between hover:bg-gray-50 ${
                          !rule.is_enabled ? 'opacity-50' : ''
                        }`}
                        onMouseEnter={() => handleRuleMouseEnter(rule)}
                        onMouseLeave={handleRuleMouseLeave}
                      >
                        <div className="flex-1 min-w-0">
                          <div className="flex items-center gap-2">
                            <span className="font-medium text-sm text-gray-900 truncate">
                              {rule.rule_name}
                            </span>
                            <span className="text-xs px-1.5 py-0.5 bg-gray-100 rounded">
                              {getRuleTypeDisplayName(rule.rule_type)}
                            </span>
                            {rule.file_pattern && (
                              <span className="text-xs text-purple-600 bg-purple-100 px-2 py-0.5 rounded truncate max-w-[120px]">
                                {rule.file_pattern}
                              </span>
                            )}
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

      {/* Modal */}
      <CustomRuleModal
        isOpen={isModalOpen}
        onClose={handleCloseModal}
        projectId={projectId}
        rule={editingRule}
        onRuleSaved={handleRuleSaved}
      />
    </div>
  )
}
