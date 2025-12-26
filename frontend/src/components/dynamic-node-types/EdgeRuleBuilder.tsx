// P9-030: EdgeRuleBuilder - Builder for edge rules in dynamic node types
// P9-033: Updated to support new array field types
import { useState } from 'react'
import { Plus, Trash2, AlertCircle, Link2 } from 'lucide-react'
import { Button } from '@/components/ui/Button'
import type { EdgeRule, MatchStrategy, OutputFieldDef } from '@/types/dynamic-node-type'
import { isArrayType, getFieldTypeDisplayName } from '@/types/dynamic-node-type'

interface EdgeRuleBuilderProps {
  rules: EdgeRule[]
  outputFields: OutputFieldDef[]
  onChange: (rules: EdgeRule[]) => void
  /** Dynamic node types from project (for suggestions) */
  dynamicNodeTypes?: string[]
}

const MATCH_STRATEGIES: { value: MatchStrategy; label: string; description: string }[] = [
  { value: 'qualified_name', label: 'Qualified Name', description: 'Match by fully qualified name (e.g., com.example.MyClass)' },
  { value: 'simple_name', label: 'Simple Name', description: 'Match by simple class/function name (e.g., MyClass)' },
  { value: 'file_path', label: 'File Path', description: 'Match by relative file path' },
  { value: 'regex', label: 'Regex Pattern', description: 'Match using custom regex pattern' },
]

const COMMON_EDGE_TYPES = [
  'REFERENCES',
  'USES',
  'DEPENDS_ON',
  'IMPORTS',
  'RENDERS',
  'INCLUDES',
  'CALLS',
  'EXTENDS',
  'IMPLEMENTS',
]

const SYSTEM_TARGET_NODE_TYPES = [
  'Class',
  'Function',
  'Method',
  'Module',
  'Interface',
  'File',
  'Package',
]

interface EditingRule {
  index: number | null
  field: string
  edge_type: string
  target_node_type: string
  target_node_label: 'System Node' | 'Dynamic Node' | '' // Track if targeting system or dynamic nodes
  match_strategy: MatchStrategy
  regex_pattern: string
  target_property: string
}

const DEFAULT_RULE: EditingRule = {
  index: null,
  field: '',
  edge_type: 'REFERENCES',
  target_node_type: 'Class',
  target_node_label: '',
  match_strategy: 'qualified_name',
  regex_pattern: '',
  target_property: '',
}

export function EdgeRuleBuilder({ rules, outputFields, onChange, dynamicNodeTypes = [] }: EdgeRuleBuilderProps) {
  const [editingRule, setEditingRule] = useState<EditingRule | null>(null)
  const [error, setError] = useState<string | null>(null)

  // P9-033: Get string, string_array, integer_array, or object_array fields for edge rules
  const eligibleFields = outputFields.filter((f) => {
    const ft = f.field_type
    if (typeof ft === 'string') {
      return ft === 'string' || isArrayType(ft)
    }
    // For nested schemas, include object_array_with_schema
    return isArrayType(ft)
  })

  // Save rule
  const handleSaveRule = () => {
    if (!editingRule) return

    // Validate
    if (!editingRule.field) {
      setError('Output field is required')
      return
    }
    if (!editingRule.edge_type.trim()) {
      setError('Edge type is required')
      return
    }
    if (!editingRule.target_node_type.trim()) {
      setError('Target node type is required')
      return
    }
    if (editingRule.match_strategy === 'regex' && !editingRule.regex_pattern.trim()) {
      setError('Regex pattern is required for regex match strategy')
      return
    }

    const newRule: EdgeRule = {
      field: editingRule.field,
      edge_type: editingRule.edge_type.trim(),
      target_node_type: editingRule.target_node_type.trim(),
      match_strategy: editingRule.match_strategy,
      regex_pattern: editingRule.match_strategy === 'regex' ? editingRule.regex_pattern.trim() : undefined,
      target_property: editingRule.target_property.trim() || undefined,
    }

    if (editingRule.index !== null) {
      const newRules = [...rules]
      newRules[editingRule.index] = newRule
      onChange(newRules)
    } else {
      onChange([...rules, newRule])
    }

    setEditingRule(null)
    setError(null)
  }

  // Delete rule
  const handleDeleteRule = (index: number) => {
    onChange(rules.filter((_, i) => i !== index))
  }

  // Edit rule
  const handleEditRule = (index: number) => {
    const rule = rules[index]
    // Determine if this is targeting a system node, known dynamic node, or custom
    const isSystemNode = SYSTEM_TARGET_NODE_TYPES.includes(rule.target_node_type)
    const isKnownDynamicNode = dynamicNodeTypes.includes(rule.target_node_type)

    setEditingRule({
      index,
      field: rule.field,
      edge_type: rule.edge_type,
      target_node_type: rule.target_node_type,
      target_node_label: isSystemNode ? 'System Node' : (isKnownDynamicNode || rule.target_node_type) ? 'Dynamic Node' : '',
      match_strategy: rule.match_strategy,
      regex_pattern: rule.regex_pattern || '',
      target_property: rule.target_property || '',
    })
    setError(null)
  }

  // Add new rule
  const handleAddRule = () => {
    if (eligibleFields.length === 0) {
      setError('Add string or string_array output fields first to create edge rules')
      return
    }
    setEditingRule({
      ...DEFAULT_RULE,
      field: eligibleFields[0]?.name || '',
    })
    setError(null)
  }

  return (
    <div className="space-y-3">
      {/* Rules list */}
      {rules.length > 0 && (
        <div className="border border-gray-200 rounded-md divide-y divide-gray-200">
          {rules.map((rule, index) => (
            <div key={index} className="px-3 py-2 hover:bg-gray-50">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-2 text-sm">
                  <Link2 className="h-4 w-4 text-purple-500" />
                  <code className="bg-purple-100 text-purple-700 px-1.5 py-0.5 rounded text-xs">
                    {rule.field}
                  </code>
                  <span className="text-gray-400">→</span>
                  <span className="font-medium text-gray-700">{rule.edge_type}</span>
                  <span className="text-gray-400">→</span>
                  <span className="text-blue-600">{rule.target_node_type}</span>
                </div>
                <div className="flex items-center gap-1">
                  <button
                    onClick={() => handleEditRule(index)}
                    className="p-1 text-gray-400 hover:text-purple-600"
                    title="Edit"
                  >
                    <svg className="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                      <path d="M11 4H4a2 2 0 00-2 2v14a2 2 0 002 2h14a2 2 0 002-2v-7" />
                      <path d="M18.5 2.5a2.121 2.121 0 013 3L12 15l-4 1 1-4 9.5-9.5z" />
                    </svg>
                  </button>
                  <button
                    onClick={() => handleDeleteRule(index)}
                    className="p-1 text-gray-400 hover:text-red-600"
                    title="Delete"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </div>
              </div>
              <div className="mt-1 text-xs text-gray-500 flex items-center gap-2">
                <span>Match by: {MATCH_STRATEGIES.find(s => s.value === rule.match_strategy)?.label}</span>
                {rule.regex_pattern && (
                  <code className="bg-gray-100 px-1 rounded">{rule.regex_pattern}</code>
                )}
                {rule.target_property && (
                  <span>on property: <code className="bg-gray-100 px-1 rounded">{rule.target_property}</code></span>
                )}
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Error message */}
      {error && (
        <div className="flex items-center gap-2 text-sm text-red-600 bg-red-50 px-3 py-2 rounded">
          <AlertCircle className="h-4 w-4" />
          {error}
        </div>
      )}

      {/* Add/Edit rule form */}
      {editingRule ? (
        <div className="border border-purple-200 bg-white rounded-md p-3 space-y-3">
          <h5 className="text-sm font-medium text-purple-900">
            {editingRule.index !== null ? 'Edit Edge Rule' : 'New Edge Rule'}
          </h5>

          <div className="grid grid-cols-2 gap-3">
            {/* Output field */}
            <div>
              <label className="block text-xs font-medium text-gray-600 mb-1">
                Source Field *
              </label>
              <select
                value={editingRule.field}
                onChange={(e) => setEditingRule({ ...editingRule, field: e.target.value })}
                className="w-full border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
              >
                <option value="">Select field...</option>
                {eligibleFields.map((f) => (
                  <option key={f.name} value={f.name}>
                    {f.name} ({getFieldTypeDisplayName(f.field_type)})
                  </option>
                ))}
              </select>
              <p className="text-xs text-gray-400 mt-1">
                Values from this field will be matched to target nodes
              </p>
            </div>

            {/* Edge type */}
            <div>
              <label className="block text-xs font-medium text-gray-600 mb-1">
                Edge Type *
              </label>
              <input
                type="text"
                list="edge-types"
                value={editingRule.edge_type}
                onChange={(e) => setEditingRule({ ...editingRule, edge_type: e.target.value })}
                placeholder="e.g., REFERENCES"
                className="w-full border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
              />
              <datalist id="edge-types">
                {COMMON_EDGE_TYPES.map((t) => (
                  <option key={t} value={t} />
                ))}
              </datalist>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            {/* Target node type */}
            <div>
              <label className="block text-xs font-medium text-gray-600 mb-1">
                Target Node Type *
                <span className="ml-1 text-gray-400" title="System nodes have fixed labels (Class, Method, etc.). Dynamic nodes are created from your custom rules and share the 'DynamicNode' label">
                  <svg className="h-3 w-3 inline" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
                    <circle cx="12" cy="12" r="10"></circle>
                    <line x1="12" y1="16" x2="12" y2="12"></line>
                    <line x1="12" y1="8" x2="12.01" y2="8"></line>
                  </svg>
                </span>
              </label>
              <select
                value={editingRule.target_node_label}
                onChange={(e) => {
                  const newLabel = e.target.value as 'System Node' | 'Dynamic Node' | ''
                  setEditingRule({
                    ...editingRule,
                    target_node_label: newLabel,
                    target_node_type: newLabel === '' ? '' : newLabel === 'System Node' ? 'Class' : ''
                  })
                }}
                className="w-full border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500 mb-2"
              >
                <option value="">Select target type...</option>
                <option value="System Node">System Node Types</option>
                <option value="Dynamic Node">Dynamic Node Type</option>
              </select>

              {editingRule.target_node_label === 'System Node' && (
                <input
                  type="text"
                  list="system-target-types"
                  value={editingRule.target_node_type}
                  onChange={(e) => setEditingRule({ ...editingRule, target_node_type: e.target.value })}
                  placeholder="e.g., Class, Method, Module"
                  className="w-full border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
                />
              )}

              {editingRule.target_node_label === 'Dynamic Node' && (
                <input
                  type="text"
                  list="dynamic-target-types"
                  value={editingRule.target_node_type}
                  onChange={(e) => setEditingRule({ ...editingRule, target_node_type: e.target.value })}
                  placeholder="Enter Dynamic Node type (e.g., View, Template, Page)"
                  className="w-full border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
                />
              )}

              <datalist id="system-target-types">
                {SYSTEM_TARGET_NODE_TYPES.map((t) => (
                  <option key={t} value={t} />
                ))}
              </datalist>
              <datalist id="dynamic-target-types">
                {dynamicNodeTypes.map((t) => (
                  <option key={t} value={t} />
                ))}
              </datalist>
            </div>

            {/* Match strategy */}
            <div>
              <label className="block text-xs font-medium text-gray-600 mb-1">
                Match Strategy
              </label>
              <select
                value={editingRule.match_strategy}
                onChange={(e) => setEditingRule({ ...editingRule, match_strategy: e.target.value as MatchStrategy })}
                className="w-full border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
              >
                {MATCH_STRATEGIES.map((s) => (
                  <option key={s.value} value={s.value}>
                    {s.label}
                  </option>
                ))}
              </select>
            </div>
          </div>

          {/* Match strategy description */}
          <p className="text-xs text-gray-500 bg-gray-50 px-2 py-1 rounded">
            {MATCH_STRATEGIES.find(s => s.value === editingRule.match_strategy)?.description}
          </p>

          {/* Regex pattern (for regex strategy) */}
          {editingRule.match_strategy === 'regex' && (
            <div>
              <label className="block text-xs font-medium text-gray-600 mb-1">
                Regex Pattern *
              </label>
              <input
                type="text"
                value={editingRule.regex_pattern}
                onChange={(e) => setEditingRule({ ...editingRule, regex_pattern: e.target.value })}
                placeholder="e.g., ^com\.example\.(.+)$"
                className="w-full font-mono border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
              />
              <p className="text-xs text-gray-400 mt-1">
                Use capture groups to extract the matching portion
              </p>
            </div>
          )}

          {/* Target property (optional) */}
          <div>
            <label className="block text-xs font-medium text-gray-600 mb-1">
              Target Property (optional)
            </label>
            <input
              type="text"
              value={editingRule.target_property}
              onChange={(e) => setEditingRule({ ...editingRule, target_property: e.target.value })}
              placeholder="Default: qualified_name"
              className="w-full font-mono border border-gray-300 rounded px-2 py-1.5 text-sm focus:ring-purple-500 focus:border-purple-500"
            />
            <p className="text-xs text-gray-400 mt-1">
              The node property to match against. Defaults to qualified_name for qualified_name strategy, name for simple_name strategy.
            </p>
          </div>

          {/* Form actions */}
          <div className="flex items-center gap-2 pt-2">
            <Button size="sm" onClick={handleSaveRule}>
              {editingRule.index !== null ? 'Update' : 'Add'} Rule
            </Button>
            <Button
              size="sm"
              variant="outline"
              onClick={() => {
                setEditingRule(null)
                setError(null)
              }}
            >
              Cancel
            </Button>
          </div>
        </div>
      ) : (
        <Button
          variant="outline"
          onClick={handleAddRule}
          className="w-full"
          disabled={eligibleFields.length === 0}
        >
          <Plus className="h-4 w-4 mr-1" />
          Add Edge Rule
        </Button>
      )}

      {/* Empty state */}
      {rules.length === 0 && !editingRule && (
        <p className="text-sm text-gray-500 text-center py-2">
          {eligibleFields.length === 0
            ? 'Add string or string_array output fields first to create edge rules.'
            : 'No edge rules defined. Add rules to create relationships from extracted data to existing graph nodes.'}
        </p>
      )}

      {/* Help text */}
      {rules.length === 0 && eligibleFields.length > 0 && (
        <div className="bg-blue-50 border border-blue-200 rounded p-2 text-xs text-blue-700">
          <strong>Example:</strong> If you extract <code className="bg-blue-100 px-1 rounded">java_imports</code> (string_array)
          containing ["com.example.UserService", "com.example.OrderService"], you can create REFERENCES edges
          to Class nodes by matching on qualified_name.
        </div>
      )}
    </div>
  )
}
