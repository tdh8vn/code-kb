// P9-020: EnrichmentRuleEditor - Editor for enrichment rules
// P9-040: Dynamic classification values from project configuration
// P9-041: Load definition_types and node_classifications from graph data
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
  Loader2,
} from 'lucide-react'
import { Button } from '@/components/ui/Button'
import { enrichmentRulesApi } from '@/services/api/enrichment-rules'
import { dynamicNodeTypesApi } from '@/services/api/dynamic-node-types'
import { graphApi } from '@/services/api/graph'
import { SelectiveJobProgressModal } from '@/components/enrichment'
import { useRunEnrichmentRule } from '@/hooks/useSelectiveEnrichment'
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
  /** Whether selective enrichment can be run (project must be enriched) */
  canRunSelective?: boolean
}

interface EditingRule {
  id?: string
  rule_name: string
  description: string
  rule_type: RuleType
  path_pattern: string
  node_type: string // @deprecated: Use definition_type in API calls
  definition_type?: string // V2: Semantic type for code definitions
  node_classifications: string  // P9-040: Comma-separated classifications (match ANY)
  // Match condition fields
  name_pattern: string         // Regex for entity name matching
  extends_class: string        // Parent class to match
  implements_interface: string // Interface to match
  action_type: ActionType
  template_id: string
  priority: number
  is_active: boolean
}

// Helper to get definition type from rule (prefers definition_type over node_type)
const getDefinitionType = (rule: EditingRule | EnrichmentRule): string => {
  if ('definition_type' in rule && rule.definition_type) {
    return rule.definition_type
  }
  return rule.node_type || ''
}

const DEFAULT_RULE: EditingRule = {
  rule_name: '',
  description: '',
  rule_type: 'combined',
  path_pattern: '',
  node_type: '',
  node_classifications: '',  // P9-040
  // Match condition fields
  name_pattern: '',
  extends_class: '',
  implements_interface: '',
  action_type: 'use_template',
  template_id: '',
  priority: 0,
  is_active: true,
}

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
  canRunSelective = false,
}: EnrichmentRuleEditorProps) {
  const [rules, setRules] = useState<EnrichmentRule[]>([])
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [editingRule, setEditingRule] = useState<EditingRule | null>(null)
  const [isSaving, setIsSaving] = useState(false)

  // Dynamic node types from project (from dynamic_node_types table)
  const [dynamicNodeTypes, setDynamicNodeTypes] = useState<string[]>([])

  // P9-041: Graph-based data (actual values from graph)
  const [graphDefinitionTypes, setGraphDefinitionTypes] = useState<string[]>([])
  const [graphClassifications, setGraphClassifications] = useState<string[]>([])
  // Node type counts from graph (for display purposes)
  const [definitionTypeCounts, setDefinitionTypeCounts] = useState<Record<string, number>>({})
  const [classificationCounts, setClassificationCounts] = useState<Record<string, number>>({})

  // Selective enrichment state
  const [activeJobId, setActiveJobId] = useState<string | null>(null)
  const [showJobModal, setShowJobModal] = useState(false)
  const [runningRuleId, setRunningRuleId] = useState<string | null>(null)

  // Run enrichment rule mutation
  const runRuleMutation = useRunEnrichmentRule()

  // Test match state
  const [testPath, setTestPath] = useState('')
  const [testNodeType, setTestNodeType] = useState('')
  const [testResult, setTestResult] = useState<{
    matched: boolean
    ruleName?: string
    action?: string
  } | null>(null)

  // Combined node types: dynamic + graph-based (no hardcoded values)
  // P9-041: Merge dynamicNodeTypes + graphDefinitionTypes from API
  const getAllNodeTypes = useCallback((): string[] => {
    const combined: Set<string> = new Set()
    // Add dynamic node types from dynamic_node_types table
    dynamicNodeTypes.forEach(dt => combined.add(dt))
    // Add actual definition_types from graph API
    graphDefinitionTypes.forEach(gt => combined.add(gt))
    return [...combined].sort()
  }, [dynamicNodeTypes, graphDefinitionTypes])

  // P9-040/P9-041: Get classification options
  // Merge: template classifications + graph classifications + fallback
  const getClassificationOptions = useCallback((): string[] => {
    const combined: Set<string> = new Set()

    // 1. Add classifications from templates (availableClassifications prop)
    if (availableClassifications && Object.keys(availableClassifications).length > 0) {
      Object.values(availableClassifications).flat().forEach(c => combined.add(c))
    }

    // 2. Add actual classifications from graph data
    graphClassifications.forEach(c => combined.add(c))

    // 3. If nothing available, use fallback
    if (combined.size === 0) {
      return FALLBACK_CLASSIFICATIONS
    }

    return [...combined].sort()
  }, [availableClassifications, graphClassifications])

  // Load dynamic node types
  const loadDynamicNodeTypes = useCallback(async () => {
    try {
      const types = await dynamicNodeTypesApi.list(projectId, { is_active: true })
      // Extract unique target_node_type names from dynamic node types
      const nodeTypeNames = types.map(t => t.target_node_type).filter(Boolean)
      setDynamicNodeTypes([...new Set(nodeTypeNames)])
    } catch (err) {
      console.error('Failed to load dynamic node types:', err)
      // Don't show error - just use system types only
    }
  }, [projectId])

  // P9-041: Load definition_types and classifications from graph node-types API
  const loadGraphData = useCallback(async () => {
    try {
      // Load node types from new unified API endpoint
      const nodeTypesData = await graphApi.getNodeTypes(projectId)
      setGraphDefinitionTypes(nodeTypesData.definition_types)
      setGraphClassifications(nodeTypesData.node_classifications)
      // Store counts for display
      setDefinitionTypeCounts(nodeTypesData.definition_type_counts || {})
      setClassificationCounts(nodeTypesData.classification_counts || {})
    } catch (err) {
      console.error('Failed to load graph node types:', err)
      // Don't show error - dropdown will be empty until graph is indexed
    }
  }, [projectId])

  // Load dynamic node types and graph data on mount
  useEffect(() => {
    loadDynamicNodeTypes()
    loadGraphData()
  }, [loadDynamicNodeTypes, loadGraphData])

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
      // Convert node_classifications from comma-separated string to array
      const classificationsArray = editingRule.node_classifications
        ? editingRule.node_classifications.split(',').map(c => c.trim()).filter(c => c)
        : null

      // V2: Send definition_type (preferred) alongside node_type for backward compatibility
      const definitionType = editingRule.node_type || null
      const request: CreateEnrichmentRuleRequest = {
        rule_name: editingRule.rule_name,
        description: editingRule.description || null,
        rule_type: editingRule.rule_type,
        path_pattern: editingRule.path_pattern || null,
        node_type: definitionType, // @deprecated: kept for backward compatibility
        definition_type: definitionType, // V2: preferred field
        node_classifications: classificationsArray && classificationsArray.length > 0 ? classificationsArray : null,
        // Match condition fields
        name_pattern: editingRule.name_pattern || null,
        extends_class: editingRule.extends_class || null,
        implements_interface: editingRule.implements_interface || null,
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
    if (!testNodeType) {
      setError('Select a node type to test')
      return
    }

    try {
      // V2: Send definition_type (preferred) alongside node_type
      const result = await enrichmentRulesApi.testMatch(projectId, {
        file_path: testPath,
        node_type: testNodeType, // @deprecated
        definition_type: testNodeType, // V2: preferred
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
    // V2: Use getDefinitionType to prefer definition_type over node_type
    const defType = getDefinitionType(rule)
    setEditingRule({
      id: rule.id,
      rule_name: rule.rule_name,
      description: rule.description || '',
      rule_type: rule.rule_type,
      path_pattern: rule.path_pattern || '',
      node_type: defType, // Form field still uses node_type internally
      definition_type: defType,
      node_classifications: rule.node_classifications ? rule.node_classifications.join(', ') : '',  // P9-040
      // Match condition fields
      name_pattern: rule.name_pattern || '',
      extends_class: rule.extends_class || '',
      implements_interface: rule.implements_interface || '',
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

  // Run enrichment rule
  const handleRunRule = async (rule: EnrichmentRule) => {
    setRunningRuleId(rule.id)
    try {
      const job = await runRuleMutation.mutateAsync({
        projectId,
        ruleId: rule.id,
      })
      setActiveJobId(job.id)
      setShowJobModal(true)
    } catch (e) {
      console.error('Failed to run rule:', e)
      setError('Failed to start enrichment job')
    } finally {
      setRunningRuleId(null)
    }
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
                {getAllNodeTypes().map((type: string) => {
                  const count = definitionTypeCounts[type] || 0
                  const label = count > 0 ? `${type} (${count})` : type
                  return (
                    <option key={type} value={type}>{label}</option>
                  )
                })}
              </select>
              {(dynamicNodeTypes.length > 0 || graphDefinitionTypes.length > 0) && (
                <p className="text-xs text-gray-500 mt-1">
                  {graphDefinitionTypes.length > 0 && (
                    <span className="text-green-600">{graphDefinitionTypes.length} from graph</span>
                  )}
                  {dynamicNodeTypes.length > 0 && graphDefinitionTypes.length > 0 && ', '}
                  {dynamicNodeTypes.length > 0 && (
                    <span className="text-purple-600">{dynamicNodeTypes.length} dynamic</span>
                  )}
                </p>
              )}
              {graphDefinitionTypes.length === 0 && dynamicNodeTypes.length === 0 && (
                <p className="text-xs text-gray-400 mt-1">
                  Index project to populate node types
                </p>
              )}
            </div>
          </div>

          {/* P9-040: Node Classifications - Multi-select dropdown */}
          <div>
            <label className="block text-sm font-medium text-gray-700 mb-1">
              Node Classifications (Step 1 result)
            </label>
            {getClassificationOptions().length > 0 ? (
              <div className="space-y-2">
                <select
                  multiple
                  value={editingRule.node_classifications ? editingRule.node_classifications.split(',').map(s => s.trim()).filter(Boolean) : []}
                  onChange={(e) => {
                    const selectedOptions = Array.from(e.target.selectedOptions, option => option.value)
                    setEditingRule({ ...editingRule, node_classifications: selectedOptions.join(', ') })
                  }}
                  className="w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500 min-h-[100px]"
                >
                  {getClassificationOptions().map((classification: string) => {
                    const count = classificationCounts[classification] || 0
                    const label = count > 0 ? `${classification} (${count})` : classification
                    return (
                      <option key={classification} value={classification}>{label}</option>
                    )
                  })}
                </select>
                <p className="text-xs text-gray-500">
                  Hold Ctrl/Cmd to select multiple. Match ANY selected classification.
                  {graphClassifications.length > 0 && (
                    <span className="text-green-600 ml-1">({graphClassifications.length} from graph)</span>
                  )}
                </p>
                {editingRule.node_classifications && (
                  <div className="flex flex-wrap gap-1">
                    {editingRule.node_classifications.split(',').map(s => s.trim()).filter(Boolean).map((c, i) => (
                      <span
                        key={i}
                        className="inline-flex items-center px-2 py-0.5 rounded text-xs font-medium bg-orange-100 text-orange-700"
                      >
                        {c}
                        <button
                          type="button"
                          onClick={() => {
                            const current = editingRule.node_classifications.split(',').map(s => s.trim()).filter(Boolean)
                            const updated = current.filter(x => x !== c)
                            setEditingRule({ ...editingRule, node_classifications: updated.join(', ') })
                          }}
                          className="ml-1 text-orange-500 hover:text-orange-700"
                        >
                          ×
                        </button>
                      </span>
                    ))}
                  </div>
                )}
              </div>
            ) : (
              <div className="bg-gray-50 border border-gray-200 rounded-md p-3 text-sm text-gray-500">
                <p>No classifications available.</p>
                <p className="text-xs mt-1">Run classification on your project first to see available options.</p>
              </div>
            )}
          </div>

          {/* Advanced Match Conditions */}
          <div className="border-t border-gray-200 pt-4 mt-4">
            <h5 className="text-sm font-medium text-gray-700 mb-3">
              Advanced Match Conditions (Entity Metadata)
            </h5>

            <div className="grid grid-cols-2 gap-4">
              {/* Name Pattern */}
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Name Pattern (Regex)
                </label>
                <input
                  type="text"
                  value={editingRule.name_pattern}
                  onChange={(e) => setEditingRule({ ...editingRule, name_pattern: e.target.value })}
                  placeholder="e.g., .*Controller$"
                  className="w-full font-mono border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
                />
                <p className="text-xs text-gray-500 mt-1">
                  Case-sensitive regex for entity name
                </p>
              </div>

              {/* Extends Class */}
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Extends Class
                </label>
                <input
                  type="text"
                  value={editingRule.extends_class}
                  onChange={(e) => setEditingRule({ ...editingRule, extends_class: e.target.value })}
                  placeholder="e.g., BaseController"
                  className="w-full font-mono border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
                />
                <p className="text-xs text-gray-500 mt-1">
                  Parent class the entity must extend
                </p>
              </div>

              {/* Implements Interface */}
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Implements Interface
                </label>
                <input
                  type="text"
                  value={editingRule.implements_interface}
                  onChange={(e) => setEditingRule({ ...editingRule, implements_interface: e.target.value })}
                  placeholder="e.g., Serializable"
                  className="w-full font-mono border border-gray-300 rounded-md px-3 py-2 text-sm focus:ring-blue-500 focus:border-blue-500"
                />
                <p className="text-xs text-gray-500 mt-1">
                  Interface the entity must implement
                </p>
              </div>
            </div>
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
                    {/* V2: Use getDefinitionType for display (prefers definition_type) */}
                    {getDefinitionType(rule) && <div className="text-purple-600">{getDefinitionType(rule)}</div>}
                    {rule.node_classifications && rule.node_classifications.length > 0 && (
                      <div className="text-orange-600" title="Node Classifications (match ANY)">
                        [{rule.node_classifications.join(', ')}]
                      </div>
                    )}
                    {rule.name_pattern && (
                      <div className="text-blue-600" title="Name Pattern (Regex)">
                        ~/{rule.name_pattern}/
                      </div>
                    )}
                    {rule.extends_class && (
                      <div className="text-pink-600" title="Extends Class">
                        extends {rule.extends_class}
                      </div>
                    )}
                    {rule.implements_interface && (
                      <div className="text-cyan-600" title="Implements Interface">
                        impl {rule.implements_interface}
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
                      {canRunSelective && rule.is_active && (
                        <button
                          onClick={() => handleRunRule(rule)}
                          disabled={runningRuleId === rule.id || runRuleMutation.isPending}
                          className="p-1 text-green-500 hover:text-green-700 disabled:opacity-50"
                          title="Run this enrichment rule on matching entities"
                        >
                          {runningRuleId === rule.id ? (
                            <Loader2 className="h-4 w-4 animate-spin" />
                          ) : (
                            <Play className="h-4 w-4" />
                          )}
                        </button>
                      )}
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
              disabled={getAllNodeTypes().length === 0}
            >
              <option value="">Select type...</option>
              {getAllNodeTypes().map((type: string) => (
                <option key={type} value={type}>{type}</option>
              ))}
            </select>
            {getAllNodeTypes().length === 0 && (
              <p className="text-xs text-gray-400 mt-1">Index project first</p>
            )}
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

      {/* Job Progress Modal */}
      <SelectiveJobProgressModal
        projectId={projectId}
        jobId={activeJobId}
        open={showJobModal}
        onOpenChange={setShowJobModal}
        onComplete={() => {
          setShowJobModal(false)
          setActiveJobId(null)
        }}
      />
    </div>
  )
}
