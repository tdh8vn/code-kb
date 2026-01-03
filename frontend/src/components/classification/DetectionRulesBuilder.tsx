// P9-040: DetectionRulesBuilder - Visual builder for detection rules (pre-LLM heuristics)
import { useState } from 'react'
import { Plus, Trash2, ChevronDown, ChevronUp, Info } from 'lucide-react'
import { Button } from '@/components/ui/Button'
import { Input } from '@/components/ui/Input'
import type { DetectionRule, DetectionConditions } from '@/types/node-classification'

interface DetectionRulesBuilderProps {
  rules: DetectionRule[]
  classificationValues: string[]
  onChange: (rules: DetectionRule[]) => void
}

const DEFAULT_RULE: DetectionRule = {
  classification: '',
  conditions: {
    markers: [],
    name_patterns: [],
    extends_classes: [],
    implements_interfaces: [],
    path_patterns: [],
  },
  confidence: 0.9,
}

export function DetectionRulesBuilder({
  rules,
  classificationValues,
  onChange,
}: DetectionRulesBuilderProps) {
  const [expandedIndex, setExpandedIndex] = useState<number | null>(null)

  const handleAddRule = () => {
    const newRule: DetectionRule = {
      ...DEFAULT_RULE,
      classification: classificationValues[0] || '',
    }
    onChange([...rules, newRule])
    setExpandedIndex(rules.length)
  }

  const handleRemoveRule = (index: number) => {
    const newRules = rules.filter((_, i) => i !== index)
    onChange(newRules)
    if (expandedIndex === index) {
      setExpandedIndex(null)
    } else if (expandedIndex !== null && expandedIndex > index) {
      setExpandedIndex(expandedIndex - 1)
    }
  }

  const handleUpdateRule = (index: number, updatedRule: DetectionRule) => {
    const newRules = [...rules]
    newRules[index] = updatedRule
    onChange(newRules)
  }

  const toggleExpand = (index: number) => {
    setExpandedIndex(expandedIndex === index ? null : index)
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <h4 className="text-sm font-medium text-gray-700 dark:text-gray-300">
            Detection Rules (Pre-LLM Heuristics)
          </h4>
          <div className="group relative">
            <Info className="h-4 w-4 text-gray-400 cursor-help" />
            <div className="absolute left-0 bottom-full mb-2 w-72 p-2 bg-gray-900 text-white text-xs rounded shadow-lg opacity-0 group-hover:opacity-100 transition-opacity pointer-events-none z-10">
              Detection rules are evaluated before calling the LLM. If a rule matches, the classification is assigned immediately with high confidence. Use for common patterns like @Entity annotations.
            </div>
          </div>
        </div>
        <Button
          type="button"
          variant="outline"
          size="sm"
          onClick={handleAddRule}
          disabled={classificationValues.length === 0}
        >
          <Plus className="h-4 w-4 mr-1" />
          Add Rule
        </Button>
      </div>

      {classificationValues.length === 0 && (
        <p className="text-sm text-amber-600 dark:text-amber-400">
          Add classification values above before creating detection rules.
        </p>
      )}

      {/* Rules List */}
      {rules.length === 0 ? (
        <p className="text-sm text-gray-500 dark:text-gray-400 py-4 text-center border border-dashed border-gray-300 dark:border-gray-600 rounded-lg">
          No detection rules defined. Nodes will be classified using LLM only.
        </p>
      ) : (
        <div className="space-y-2">
          {rules.map((rule, index) => (
            <DetectionRuleCard
              key={index}
              rule={rule}
              index={index}
              classificationValues={classificationValues}
              isExpanded={expandedIndex === index}
              onToggle={() => toggleExpand(index)}
              onUpdate={(updatedRule) => handleUpdateRule(index, updatedRule)}
              onRemove={() => handleRemoveRule(index)}
            />
          ))}
        </div>
      )}
    </div>
  )
}

// Individual Rule Card
interface DetectionRuleCardProps {
  rule: DetectionRule
  index: number
  classificationValues: string[]
  isExpanded: boolean
  onToggle: () => void
  onUpdate: (rule: DetectionRule) => void
  onRemove: () => void
}

function DetectionRuleCard({
  rule,
  index,
  classificationValues,
  isExpanded,
  onToggle,
  onUpdate,
  onRemove,
}: DetectionRuleCardProps) {
  const conditionCount = countConditions(rule.conditions)
  const hasEmptyConditions = conditionCount === 0

  return (
    <div className={`border rounded-lg overflow-hidden ${
      hasEmptyConditions
        ? 'border-amber-400 dark:border-amber-600'
        : 'border-gray-200 dark:border-gray-700'
    }`}>
      {/* Header */}
      <div
        className={`flex items-center justify-between px-4 py-3 cursor-pointer ${
          hasEmptyConditions
            ? 'bg-amber-50 dark:bg-amber-900/20'
            : 'bg-gray-50 dark:bg-gray-800'
        }`}
        onClick={onToggle}
      >
        <div className="flex items-center gap-3">
          {isExpanded ? (
            <ChevronUp className="h-4 w-4 text-gray-500" />
          ) : (
            <ChevronDown className="h-4 w-4 text-gray-500" />
          )}
          <span className="font-medium text-gray-900 dark:text-gray-100">
            Rule {index + 1}:
          </span>
          <span className="px-2 py-0.5 text-xs bg-purple-100 text-purple-700 dark:bg-purple-900 dark:text-purple-300 rounded">
            {rule.classification || 'Not set'}
          </span>
          {hasEmptyConditions ? (
            <span className="text-xs px-2 py-0.5 rounded bg-amber-100 text-amber-700 dark:bg-amber-900 dark:text-amber-300">
              ⚠️ No conditions (will not match)
            </span>
          ) : (
            <span className="text-sm text-gray-500">
              ({conditionCount} condition{conditionCount !== 1 ? 's' : ''})
            </span>
          )}
          <span className={`text-xs px-2 py-0.5 rounded ${getConfidenceClass(rule.confidence)}`}>
            {Math.round(rule.confidence * 100)}% confidence
          </span>
        </div>
        <Button
          type="button"
          variant="ghost"
          size="sm"
          onClick={(e) => {
            e.stopPropagation()
            onRemove()
          }}
          className="text-red-500 hover:text-red-700"
        >
          <Trash2 className="h-4 w-4" />
        </Button>
      </div>

      {/* Expanded Content */}
      {isExpanded && (
        <div className="px-4 py-4 space-y-4 border-t border-gray-200 dark:border-gray-700">
          {/* Classification & Confidence */}
          <div className="grid grid-cols-2 gap-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Classification
              </label>
              <select
                value={rule.classification}
                onChange={(e) => onUpdate({ ...rule, classification: e.target.value })}
                className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded-md bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100"
              >
                {classificationValues.map((value) => (
                  <option key={value} value={value}>{value}</option>
                ))}
              </select>
            </div>
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Confidence ({Math.round(rule.confidence * 100)}%)
              </label>
              <input
                type="range"
                min="0.5"
                max="1"
                step="0.05"
                value={rule.confidence}
                onChange={(e) => onUpdate({ ...rule, confidence: parseFloat(e.target.value) })}
                className="w-full"
              />
            </div>
          </div>

          {/* Conditions */}
          <ConditionsEditor
            conditions={rule.conditions}
            onChange={(conditions) => onUpdate({ ...rule, conditions })}
          />
        </div>
      )}
    </div>
  )
}

// Conditions Editor
interface ConditionsEditorProps {
  conditions: DetectionConditions
  onChange: (conditions: DetectionConditions) => void
}

function ConditionsEditor({ conditions, onChange }: ConditionsEditorProps) {
  const conditionCount = countConditions(conditions)

  return (
    <div className="space-y-4">
      {conditionCount === 0 ? (
        <div className="p-3 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-md">
          <p className="text-sm text-amber-800 dark:text-amber-200 font-medium">
            ⚠️ This rule has no conditions
          </p>
          <p className="text-xs text-amber-700 dark:text-amber-300 mt-1">
            Rules without conditions will NOT match any nodes. Add at least one condition below (marker, name pattern, etc.) for this rule to work.
          </p>
        </div>
      ) : (
        <p className="text-xs text-gray-500 dark:text-gray-400">
          A node matches if ANY of the following conditions are met (OR logic):
        </p>
      )}

      {/* Markers */}
      <ConditionField
        label="Markers"
        placeholder="@Entity, @Service, @dataclass"
        values={conditions.markers || []}
        onChange={(values) => onChange({ ...conditions, markers: values })}
        hint="Match nodes with any of these markers (Java annotations, Python decorators, etc.)"
      />

      {/* Name Patterns */}
      <ConditionField
        label="Name Patterns (Regex)"
        placeholder=".*Service$, .*Repository$"
        values={conditions.name_patterns || []}
        onChange={(values) => onChange({ ...conditions, name_patterns: values })}
        hint="Match nodes whose name matches any of these regex patterns"
      />

      {/* Extends Classes */}
      <ConditionField
        label="Extends Classes"
        placeholder="BaseEntity, AbstractService"
        values={conditions.extends_classes || []}
        onChange={(values) => onChange({ ...conditions, extends_classes: values })}
        hint="Match nodes that extend any of these classes"
      />

      {/* Implements Interfaces */}
      <ConditionField
        label="Implements Interfaces"
        placeholder="Serializable, Repository"
        values={conditions.implements_interfaces || []}
        onChange={(values) => onChange({ ...conditions, implements_interfaces: values })}
        hint="Match nodes that implement any of these interfaces"
      />

      {/* Path Patterns */}
      <ConditionField
        label="Path Patterns (Glob)"
        placeholder="**/entity/**, **/dto/**"
        values={conditions.path_patterns || []}
        onChange={(values) => onChange({ ...conditions, path_patterns: values })}
        hint="Match nodes in files matching any of these glob patterns"
      />
    </div>
  )
}

// Single Condition Field
interface ConditionFieldProps {
  label: string
  placeholder: string
  values: string[]
  onChange: (values: string[]) => void
  hint: string
}

function ConditionField({ label, placeholder, values, onChange, hint }: ConditionFieldProps) {
  const [inputValue, setInputValue] = useState('')

  const handleAdd = () => {
    if (inputValue.trim() && !values.includes(inputValue.trim())) {
      onChange([...values, inputValue.trim()])
      setInputValue('')
    }
  }

  const handleRemove = (value: string) => {
    onChange(values.filter(v => v !== value))
  }

  return (
    <div>
      <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
        {label}
      </label>
      <div className="flex flex-wrap gap-1 mb-2">
        {values.map((value) => (
          <span
            key={value}
            className="inline-flex items-center gap-1 px-2 py-0.5 bg-blue-100 text-blue-700 dark:bg-blue-900 dark:text-blue-300 rounded text-xs"
          >
            <code>{value}</code>
            <button
              type="button"
              onClick={() => handleRemove(value)}
              className="hover:text-blue-900 dark:hover:text-blue-100"
            >
              x
            </button>
          </span>
        ))}
      </div>
      <div className="flex gap-2">
        <Input
          value={inputValue}
          onChange={(e) => setInputValue(e.target.value)}
          onKeyPress={(e) => {
            if (e.key === 'Enter') {
              e.preventDefault()
              handleAdd()
            }
          }}
          placeholder={placeholder}
          className="flex-1 text-sm"
        />
        <Button
          type="button"
          variant="outline"
          size="sm"
          onClick={handleAdd}
          disabled={!inputValue.trim()}
        >
          Add
        </Button>
      </div>
      <p className="mt-1 text-xs text-gray-500">{hint}</p>
    </div>
  )
}

// Helper functions
function countConditions(conditions: DetectionConditions): number {
  return (
    (conditions.markers?.length || 0) +
    (conditions.name_patterns?.length || 0) +
    (conditions.extends_classes?.length || 0) +
    (conditions.implements_interfaces?.length || 0) +
    (conditions.path_patterns?.length || 0)
  )
}

function getConfidenceClass(confidence: number): string {
  if (confidence >= 0.9) return 'bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-300'
  if (confidence >= 0.7) return 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900 dark:text-yellow-300'
  return 'bg-orange-100 text-orange-700 dark:bg-orange-900 dark:text-orange-300'
}

export default DetectionRulesBuilder
