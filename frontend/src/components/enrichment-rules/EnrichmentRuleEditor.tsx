// P9-020: EnrichmentRuleEditor - Editor for enrichment rules
// P9-040: Dynamic classification values from project configuration
import { useState, useCallback, useEffect } from 'react'
import {
  Plus,
  Trash2,
  Edit2,
  Save,
  X,
  ToggleLeft,
  ToggleRight,
  FileCode,
  Play,
  AlertCircle,
  CheckCircle2,
} from 'lucide-react'
import { Button } from '@/components/ui/Button'
import { enrichmentRulesApi } from '@/services/api/enrichment-rules'
import type {
  EnrichmentRule,
  CreateEnrichmentRuleRequest,
  RuleType,
  ActionType,
} from '@/types/enrichment-rule'
import {
  getRuleTypeLabel,
  getActionTypeLabel,
  getRuleTypeColor,
  getActionTypeColor,
} from '@/types/enrichment-rule'

interface EnrichmentRuleEditorProps {
  projectId: string
  templates?: Array<{ id: string; template_name: string; entity_type: string }>
  onRulesChange?: () => void
  /** P9-040: Dynamic classification values from project classification templates */
  availableClassifications?: Record<string, string[]>
}

interface EditingRule {
  id?: string
  rule_name: string
  description: string
  rule_type: RuleType
  path_pattern: string
  node_type: string
  node_classification: string  // P9-040
  action_type: ActionType
  template_id: string
  priority: number
  is_active: boolean
}

const DEFAULT_RULE: EditingRule = {
  rule_name: '',
  description: '',
  rule_type: 'combined',
  path_pattern: '',
  node_type: '',
  node_classification: '',  // P9-040
  action_type: 'use_template',
  template_id: '',
  priority: 0,
  is_active: true,
}

const NODE_TYPES = ['Function', 'Class', 'Method', 'Module', 'Interface', 'Enum']

// P9-040: Fallback classification values (used only when no dynamic values are available)
const FALLBACK_CLASSIFICATIONS = [
  'Entity', 'DTO', 'Service', 'Controller', 'Repository', 'View',
  'BatchJob', 'Exception', 'Config', 'Utility', 'Factory', 'Mapper',
  'Validator', 'Client', 'APIHandler', 'EventHandler', 'CRUD',
  'BusinessLogic', 'Getter', 'Setter', 'Constructor', 'Callback', 'Lifecycle', 'Unknown'
]

export function EnrichmentRuleEditor({
  projectId,
  templates = [],
  onRulesChange,
  availableClassifications,
}: EnrichmentRuleEditorProps) {
  const [rules, setRules] = useState<EnrichmentRule[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [editingRule, setEditingRule] = useState<EditingRule | null>(null)
  const [isSaving, setIsSaving] = useState(false)

  // Test match state
  const [testPath, setTestPath] = useState('')
  const [testNodeType, setTestNodeType] = useState('Function')
  const [testResult, setTestResult] = useState<{
    matched: boolean
    ruleName?: string
    action?: string
  } | null>(null)

  // P9-040: Get classification options - prefer dynamic values, fallback to hardcoded
  const getClassificationOptions = (): string[] => {
    if (availableClassifications && Object.keys(availableClassifications).length > 0) {
      // Merge all classification values from all node types
      const allValues = Object.values(availableClassifications).flat()
      return [...new Set(allValues)]
    }
    return FALLBACK_CLASSIFICATIONS
  }

  // Load rules
  const loadRules = useCallback(async () => {
    setIsLoading(true)
    setError(null)
    try {
      const data = await enrichmentRulesApi.list(projectId)
      setRules(data)
    } catch (err: any) {
      setError(err.message || 'Failed to load rules')
    } finally {
      setIsLoading(false)
    }
  }, [projectId])

  useEffect(() => {
    loadRules()
  }, [loadRules])

  // Save rule (create or update)
  const handleSave = async () => {
    if (!editingRule) return

    // Validate
    if (!editingRule.rule_name.trim()) {
      setError('Rule name is required')
      return
    }
    if (!editingRule.path_pattern && !editingRule.node_type) {
      setError('At least one condition (path pattern or node type) is required')
      return
    }
    if (editingRule.action_type === 'use_template' && !editingRule.template_id) {
      setError('Template is required when action is "Use Template"')
      return
    }

    setIsSaving(true)
    setError(null)

    try {
      const request: CreateEnrichmentRuleRequest = {
        rule_name: editingRule.rule_name,
        description: editingRule.description || null,
        rule_type: editingRule.rule_type,
        path_pattern: editingRule.path_pattern || null,
        node_type: editingRule.node_type || null,
        node_classification: editingRule.node_classification || null,  // P9-040
        action_type: editingRule.action_type,
        template_id: editingRule.action_type === 'use_template' ? editingRule.template_id : null,
        priority: editingRule.priority,
        is_active: editingRule.is_active,
      }

      if (editingRule.id) {
        await enrichmentRulesApi.update(projectId, editingRule.id, request)
      } else {
        await enrichmentRulesApi.create(projectId, request)
      }

      setEditingRule(null)
      await loadRules()
      onRulesChange?.()
    } catch (err: any) {
      setError(err.message || 'Failed to save rule')
    } finally {
      setIsSaving(false)
    }
  }

  // Delete rule
  const handleDelete = async (ruleId: string) => {
    if (!confirm('Are you sure you want to delete this rule?')) return

    try {
      await enrichmentRulesApi.delete(projectId, ruleId)
      await loadRules()
      onRulesChange?.()
    } catch (err: any) {
      setError(err.message || 'Failed to delete rule')
    }
  }

  // Toggle rule active status
  const handleToggle = async (ruleId: string) => {
    try {
      await enrichmentRulesApi.toggle(projectId, ruleId)
      await loadRules()
      onRulesChange?.()
    } catch (err: any) {
      setError(err.message || 'Failed to toggle rule')
    }
  }

  // Test match
  const handleTestMatch = async () => {
    if (!testPath.trim()) {
      setError('Enter a file path to test')
      return
    }

    try {
      const result = await enrichmentRulesApi.testMatch(projectId, {
        file_path: testPath,
        node_type: testNodeType,
      })

      if (result.matched_rule) {
        setTestResult({
          matched: true,
          ruleName: result.matched_rule.rule_name,
          action: result.should_skip ? 'Skip' : `Use template: ${result.matched_rule.template_name}`,
        })
      } else {
        setTestResult({
          matched: false,
        })
      }
    } catch (err: any) {
      setError(err.message || 'Failed to test match')
    }
  }

  // Edit existing rule
  const handleEdit = (rule: EnrichmentRule) => {
    setEditingRule({
      id: rule.id,
      rule_name: rule.rule_name,
      description: rule.description || '',
      rule_type: rule.rule_type,
      path_pattern: rule.path_pattern || '',
      node_type: rule.node_type || '',
      node_classification: rule.node_classification || '',  // P9-040
      action_type: rule.action_type,
      template_id: rule.template_id || '',
      priority: rule.priority,
      is_active: rule.is_active,
    })
    setError(null)
  }

  // Add new rule
  const handleAddNew = () => {
    setEditingRule({ ...DEFAULT_RULE })
    setError(null)
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-2">
          <FileCode className="h-5 w-5 text-blue-600" />
          <h3 className="text-lg font-medium text-gray-900">Enrichment Rules</h3>
        </div>
        <Button onClick={handleAddNew} disabled={!!editingRule}>
          <Plus className="h-4 w-4 mr-1" />
          Add Rule
        </Button>
      </div>

      {/* Description */}
      <p className="text-sm text-gray-500">
        Define rules to control which enrichment template is used for different files and node types.
        Rules are evaluated in priority order (highest first).
      </p>

      {/* Error message */}
      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-3 flex items-center gap-2 text-red-700">
          <AlertCircle className="h-4 w-4 flex-shrink-0" />
          <span className="text-sm">{error}</span>
          <button onClick={() => setError(null)} className="ml-auto">
            <X className="h-4 w-4" />
          </button>
        </div>
      )}

      {/* Edit form */}
      {editingRule && (
        <div className="border border-blue-200 bg-blue-50 rounded-lg p-4 space-y-4">
          <h4 className="font-medium text-blue-900">
            {editingRule.id ? 'Edit Rule' : 'New Rule'}
          </h4>

          <div className="grid grid-cols-2 gap-4">
            {/* Rule name */}
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Rule Name *
              </label>
              <input
                type="text"
                value={editingRule.rule_name}
                onChange={(e) => setEditingRule({ ...editingRule, rule_name: e.target.value })}
                placeholder="e.g., Skip test files"
                className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
              />
            </div>

            {/* Priority */}
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Priority (higher = first)
              </label>
              <input
                type="number"
                value={editingRule.priority}
                onChange={(e) => setEditingRule({ ...editingRule, priority: parseInt(e.target.value) || 0 })}
                className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
              />
            </div>
          </div>

          {/* Description */}
          <div>
            <label className="block text-sm font-medium text-gray-700 mb-1">
              Description
            </label>
            <input
              type="text"
              value={editingRule.description}
              onChange={(e) => setEditingRule({ ...editingRule, description: e.target.value })}
              placeholder="Optional description"
              className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
            />
          </div>

          <div className="grid grid-cols-2 gap-4">
            {/* Rule type */}
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Match Type
              </label>
              <select
                value={editingRule.rule_type}
                onChange={(e) => setEditingRule({ ...editingRule, rule_type: e.target.value as RuleType })}
                className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
              >
                <option value="combined">Combined (Path AND Node Type)</option>
                <option value="path">Path Pattern Only</option>
                <option value="node_type">Node Type Only</option>
              </select>
            </div>

            {/* Action type */}
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Action
              </label>
              <select
                value={editingRule.action_type}
                onChange={(e) => setEditingRule({ ...editingRule, action_type: e.target.value as ActionType })}
                className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
              >
                <option value="use_template">Use Template</option>
                <option value="skip">Skip Enrichment</option>
              </select>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-4">
            {/* Path pattern */}
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Path Pattern
              </label>
              <input
                type="text"
                value={editingRule.path_pattern}
                onChange={(e) => setEditingRule({ ...editingRule, path_pattern: e.target.value })}
                placeholder="e.g., src/services/**/*.ts"
                className="w-full font-mono border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
              />
              <p className="text-xs text-gray-500 mt-1">
                Supports glob patterns: *, **, ?
              </p>
            </div>

            {/* Node type */}
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Node Type
              </label>
              <select
                value={editingRule.node_type}
                onChange={(e) => setEditingRule({ ...editingRule, node_type: e.target.value })}
                className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
              >
                <option value="">Any</option>
                {NODE_TYPES.map((type) => (
                  <option key={type} value={type}>{type}</option>
                ))}
              </select>
            </div>
          </div>

          {/* P9-040: Node Classification */}
          <div>
            <label className="block text-sm font-medium text-gray-700 mb-1">
              Node Classification (Step 1 result)
            </label>
            <select
              value={editingRule.node_classification}
              onChange={(e) => setEditingRule({ ...editingRule, node_classification: e.target.value })}
              className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
            >
              <option value="">Any classification</option>
              {getClassificationOptions().map((cls) => (
                <option key={cls} value={cls}>{cls}</option>
              ))}
            </select>
            <p className="text-xs text-gray-500 mt-1">
              Match nodes with this classification from Two-Step Enrichment Step 1
              {availableClassifications && Object.keys(availableClassifications).length > 0 && (
                <span className="text-green-600 ml-1">(Using project's classification templates)</span>
              )}
            </p>
          </div>

          {/* Template selection (only for use_template action) */}
          {editingRule.action_type === 'use_template' && (
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-1">
                Enrichment Template *
              </label>
              <select
                value={editingRule.template_id}
                onChange={(e) => setEditingRule({ ...editingRule, template_id: e.target.value })}
                className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
              >
                <option value="">Select a template...</option>
                {templates.map((t) => (
                  <option key={t.id} value={t.id}>
                    {t.template_name} ({t.entity_type})
                  </option>
                ))}
              </select>
            </div>
          )}

          {/* Form actions */}
          <div className="flex items-center gap-2 pt-2">
            <Button onClick={handleSave} loading={isSaving}>
              <Save className="h-4 w-4 mr-1" />
              Save Rule
            </Button>
            <Button variant="outline" onClick={() => setEditingRule(null)}>
              <X className="h-4 w-4 mr-1" />
              Cancel
            </Button>
          </div>
        </div>
      )}

      {/* Rules list */}
      <div className="border border-gray-200 rounded-lg overflow-hidden">
        {isLoading ? (
          <div className="p-8 text-center text-gray-500">Loading rules...</div>
        ) : rules.length === 0 ? (
          <div className="p-8 text-center text-gray-500">
            <FileCode className="h-8 w-8 mx-auto mb-2 opacity-50" />
            <p>No enrichment rules defined yet.</p>
            <p className="text-sm">Click "Add Rule" to create your first rule.</p>
          </div>
        ) : (
          <table className="w-full text-sm">
            <thead className="bg-gray-50 border-b border-gray-200">
              <tr>
                <th className="px-4 py-3 text-left font-medium text-gray-600">Rule</th>
                <th className="px-4 py-3 text-left font-medium text-gray-600">Type</th>
                <th className="px-4 py-3 text-left font-medium text-gray-600">Conditions</th>
                <th className="px-4 py-3 text-left font-medium text-gray-600">Action</th>
                <th className="px-4 py-3 text-center font-medium text-gray-600">Priority</th>
                <th className="px-4 py-3 text-center font-medium text-gray-600">Active</th>
                <th className="px-4 py-3 text-right font-medium text-gray-600">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-gray-200">
              {rules.map((rule) => (
                <tr key={rule.id} className={!rule.is_active ? 'bg-gray-50 opacity-60' : ''}>
                  <td className="px-4 py-3">
                    <div className="font-medium text-gray-900">{rule.rule_name}</div>
                    {rule.description && (
                      <div className="text-xs text-gray-500 truncate max-w-xs">
                        {rule.description}
                      </div>
                    )}
                  </td>
                  <td className="px-4 py-3">
                    <span className={`inline-flex px-2 py-0.5 rounded text-xs font-medium ${getRuleTypeColor(rule.rule_type)}`}>
                      {getRuleTypeLabel(rule.rule_type)}
                    </span>
                  </td>
                  <td className="px-4 py-3 font-mono text-xs">
                    {rule.path_pattern && <div title={rule.path_pattern}>{rule.path_pattern}</div>}
                    {rule.node_type && <div className="text-purple-600">{rule.node_type}</div>}
                    {rule.node_classification && (
                      <div className="text-orange-600" title="Node Classification">
                        [{rule.node_classification}]
                      </div>
                    )}
                  </td>
                  <td className="px-4 py-3">
                    <span className={`inline-flex px-2 py-0.5 rounded text-xs font-medium ${getActionTypeColor(rule.action_type)}`}>
                      {getActionTypeLabel(rule.action_type)}
                    </span>
                    {rule.template_name && (
                      <div className="text-xs text-gray-500">{rule.template_name}</div>
                    )}
                  </td>
                  <td className="px-4 py-3 text-center font-mono">{rule.priority}</td>
                  <td className="px-4 py-3 text-center">
                    <button
                      onClick={() => handleToggle(rule.id)}
                      className="text-gray-500 hover:text-gray-700"
                    >
                      {rule.is_active ? (
                        <ToggleRight className="h-5 w-5 text-green-600" />
                      ) : (
                        <ToggleLeft className="h-5 w-5 text-gray-400" />
                      )}
                    </button>
                  </td>
                  <td className="px-4 py-3 text-right">
                    <div className="flex items-center justify-end gap-1">
                      <button
                        onClick={() => handleEdit(rule)}
                        className="p-1 text-gray-500 hover:text-blue-600"
                        title="Edit"
                      >
                        <Edit2 className="h-4 w-4" />
                      </button>
                      <button
                        onClick={() => handleDelete(rule.id)}
                        className="p-1 text-gray-500 hover:text-red-600"
                        title="Delete"
                      >
                        <Trash2 className="h-4 w-4" />
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {/* Test match section */}
      <div className="border border-gray-200 rounded-lg p-4 space-y-3">
        <h4 className="font-medium text-gray-900 flex items-center gap-2">
          <Play className="h-4 w-4" />
          Test Rule Matching
        </h4>
        <div className="grid grid-cols-3 gap-3">
          <div className="col-span-2">
            <label className="block text-xs font-medium text-gray-600 mb-1">
              File Path
            </label>
            <input
              type="text"
              value={testPath}
              onChange={(e) => setTestPath(e.target.value)}
              placeholder="e.g., src/services/auth.ts"
              className="w-full font-mono border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
            />
          </div>
          <div>
            <label className="block text-xs font-medium text-gray-600 mb-1">
              Node Type
            </label>
            <select
              value={testNodeType}
              onChange={(e) => setTestNodeType(e.target.value)}
              className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
            >
              {NODE_TYPES.map((type) => (
                <option key={type} value={type}>{type}</option>
              ))}
            </select>
          </div>
        </div>
        <div className="flex items-center gap-3">
          <Button variant="outline" size="sm" onClick={handleTestMatch}>
            <Play className="h-3 w-3 mr-1" />
            Test Match
          </Button>
          {testResult && (
            <div className={`flex items-center gap-2 text-sm ${testResult.matched ? 'text-green-600' : 'text-gray-500'}`}>
              {testResult.matched ? (
                <>
                  <CheckCircle2 className="h-4 w-4" />
                  <span>
                    Matched: <strong>{testResult.ruleName}</strong> → {testResult.action}
                  </span>
                </>
              ) : (
                <>
                  <AlertCircle className="h-4 w-4" />
                  <span>No rule matched. Default template will be used.</span>
                </>
              )}
            </div>
          )}
        </div>
      </div>

      {/* Help text */}
      <div className="bg-gray-50 border border-gray-200 rounded-lg p-3 text-sm text-gray-600">
        <strong>Pattern Examples:</strong>
        <ul className="mt-1 space-y-1 list-disc list-inside">
          <li><code className="bg-gray-100 px-1 rounded">*.test.ts</code> - Match test files</li>
          <li><code className="bg-gray-100 px-1 rounded">src/services/**/*.ts</code> - Match all TS files in services</li>
          <li><code className="bg-gray-100 px-1 rounded">**/*.generated.*</code> - Match generated files</li>
        </ul>
      </div>
    </div>
  )
}
