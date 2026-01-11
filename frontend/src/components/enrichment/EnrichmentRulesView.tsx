import { useState, useEffect } from 'react'
import { ChevronDown, ChevronRight, FileCode, Filter, CheckCircle, XCircle, AlertTriangle, ListOrdered, Settings } from 'lucide-react'
import type { EnrichmentPlan, EntityInfo, EnrichmentFileTreeNode } from '@/types/enrichment'
import type { EnrichmentRule } from '@/types/enrichment-rule'
import { getRuleTypeLabel, getRuleTypeColor, getActionTypeColor, getRuleDefinitionType } from '@/types/enrichment-rule'
import type { HighlightState } from './EnrichmentPlanViewer'
import { Button } from '@/components/ui'
import { enrichmentRulesApi } from '@/services/api/enrichment-rules'

interface EnrichmentRulesViewProps {
  plan: EnrichmentPlan
  projectId: string
  highlightState?: HighlightState
  onManageRules?: () => void
}

interface RuleWithStats {
  rule: EnrichmentRule
  matchedEntitiesCount: number
  affectedFiles: string[]
  sampleEntities: EntityInfo[]
}

export function EnrichmentRulesView({ plan, projectId, onManageRules }: EnrichmentRulesViewProps) {
  const [expandedRules, setExpandedRules] = useState<Set<string>>(new Set())
  const [rules, setRules] = useState<EnrichmentRule[]>([])
  const [rulesWithStats, setRulesWithStats] = useState<RuleWithStats[]>([])
  const [loading, setLoading] = useState(true)

  // Load rules from API
  useEffect(() => {
    loadRules()
  }, [projectId])

  // Calculate stats when rules or plan changes
  useEffect(() => {
    if (rules.length > 0 && plan) {
      calculateRuleStats()
    }
  }, [rules, plan])

  const loadRules = async () => {
    try {
      setLoading(true)
      const data = await enrichmentRulesApi.list(projectId)
      // Sort by priority (lower number = higher priority = runs first)
      const sortedRules = data.sort((a, b) => a.priority - b.priority)
      setRules(sortedRules)
    } catch (e) {
      console.error('Failed to load rules:', e)
    } finally {
      setLoading(false)
    }
  }

  const calculateRuleStats = () => {
    // Extract all entities from file tree
    const allEntities = extractEntitiesFromTree(plan.file_tree)

    const stats: RuleWithStats[] = rules.map(rule => {
      const matchedEntities = allEntities.filter(entity => doesRuleMatchEntity(rule, entity))
      const affectedFiles = [...new Set(matchedEntities.map(e => e.filePath || ''))]
        .filter(Boolean)
        .slice(0, 10) // Limit to first 10 files

      return {
        rule,
        matchedEntitiesCount: matchedEntities.length,
        affectedFiles,
        sampleEntities: matchedEntities.slice(0, 5) // First 5 for preview
      }
    })

    setRulesWithStats(stats)
  }

  const extractEntitiesFromTree = (node: EnrichmentFileTreeNode, path: string = ''): (EntityInfo & { filePath: string })[] => {
    const entities: (EntityInfo & { filePath: string })[] = []
    const currentPath = path ? `${path}/${node.name}` : node.name

    if (node.entities) {
      entities.push(...node.entities.map(e => ({
        ...e,
        filePath: currentPath
      })))
    }

    if (node.children) {
      for (const child of node.children) {
        entities.push(...extractEntitiesFromTree(child, currentPath))
      }
    }

    return entities
  }

  const doesRuleMatchEntity = (rule: EnrichmentRule, entity: EntityInfo & { filePath: string }): boolean => {
    // V2: Check definition_type match (prefers definition_type over node_type)
    const ruleDefType = getRuleDefinitionType(rule)
    if (ruleDefType && ruleDefType !== entity.type) {
      return false
    }

    // Check path_pattern match (simple glob matching)
    if (rule.path_pattern) {
      const pattern = rule.path_pattern
        .replace(/\*\*/g, '.*')
        .replace(/\*/g, '[^/]*')
        .replace(/\?/g, '.')
      const regex = new RegExp(`^${pattern}$`, 'i')
      if (!regex.test(entity.filePath)) {
        return false
      }
    }

    // Check name_pattern match
    if (rule.name_pattern) {
      try {
        const regex = new RegExp(rule.name_pattern)
        if (!regex.test(entity.name)) {
          return false
        }
      } catch {
        // Invalid regex, skip this check
      }
    }

    // Check node_classifications match (OR logic - match ANY classification)
    if (rule.node_classifications && rule.node_classifications.length > 0 && entity.node_classifications) {
      const hasAnyClassification = rule.node_classifications.some(classification =>
        entity.node_classifications?.some(c => c.toLowerCase() === classification.toLowerCase())
      )
      if (!hasAnyClassification) {
        return false
      }
    }

    // Check extends_class match
    if (rule.extends_class && entity.extends_class !== rule.extends_class) {
      return false
    }

    // Check implements_interface match
    if (rule.implements_interface && entity.implements_interfaces) {
      if (!entity.implements_interfaces.includes(rule.implements_interface)) {
        return false
      }
    }

    return true
  }

  const toggleRule = (ruleId: string) => {
    const next = new Set(expandedRules)
    if (next.has(ruleId)) {
      next.delete(ruleId)
    } else {
      next.add(ruleId)
    }
    setExpandedRules(next)
  }

  const formatConditions = (rule: EnrichmentRule): string[] => {
    const conditions: string[] = []

    if (rule.path_pattern) {
      conditions.push(`Path: ${rule.path_pattern}`)
    }
    // V2: Display definition_type (prefers definition_type over node_type)
    const defType = getRuleDefinitionType(rule)
    if (defType) {
      conditions.push(`Node: ${defType}`)
    }
    if (rule.node_classifications && rule.node_classifications.length > 0) {
      conditions.push(`Classifications: ${rule.node_classifications.join(', ')}`)
    }
    if (rule.name_pattern) {
      conditions.push(`Name: ${rule.name_pattern}`)
    }
    if (rule.extends_class) {
      conditions.push(`Extends: ${rule.extends_class}`)
    }
    if (rule.implements_interface) {
      conditions.push(`Implements: ${rule.implements_interface}`)
    }

    return conditions
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center py-8">
        <div className="animate-spin h-8 w-8 border-4 border-blue-500 border-t-transparent rounded-full"></div>
      </div>
    )
  }

  if (rules.length === 0) {
    return (
      <div className="text-center py-12 bg-gray-50 rounded-lg">
        <ListOrdered className="h-12 w-12 text-gray-400 mx-auto mb-4" />
        <h3 className="text-lg font-medium text-gray-900 mb-2">No Enrichment Rules Configured</h3>
        <p className="text-gray-600 mb-4">
          Rules determine which template is used for each entity during enrichment.
          <br />
          Without rules, the default template for each entity type will be used.
        </p>
        <Button onClick={onManageRules}>
          <Settings className="h-4 w-4 mr-2" />
          Configure Rules
        </Button>
      </div>
    )
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between mb-4">
        <div>
          <h3 className="text-lg font-medium text-gray-900 flex items-center gap-2">
            <ListOrdered className="h-5 w-5" />
            Enrichment Rules Execution Order
          </h3>
          <p className="text-sm text-gray-500 mt-1">
            Rules are evaluated in priority order (lower number = higher priority).
            First matching rule determines the template.
          </p>
        </div>
        <Button variant="outline" size="sm" onClick={onManageRules}>
          <Settings className="h-4 w-4 mr-2" />
          Manage Rules
        </Button>
      </div>

      {/* Rules List */}
      <div className="space-y-3">
        {rulesWithStats.map((ruleStats) => {
          const { rule, matchedEntitiesCount, affectedFiles, sampleEntities } = ruleStats
          const isExpanded = expandedRules.has(rule.id)
          const conditions = formatConditions(rule)

          return (
            <div
              key={rule.id}
              className={`bg-white border rounded-lg ${
                rule.is_active ? 'border-gray-200' : 'border-gray-100 opacity-60'
              }`}
            >
              {/* Rule Header */}
              <div
                className="flex items-center justify-between p-4 cursor-pointer hover:bg-gray-50"
                onClick={() => toggleRule(rule.id)}
              >
                <div className="flex items-center gap-3">
                  {/* Priority Badge */}
                  <div className="flex flex-col items-center">
                    <span className="text-xs text-gray-500">Priority</span>
                    <span className="text-lg font-bold text-gray-700">{rule.priority}</span>
                  </div>

                  {/* Expand/Collapse Icon */}
                  <button className="p-1 hover:bg-gray-200 rounded">
                    {isExpanded ? (
                      <ChevronDown className="h-4 w-4 text-gray-500" />
                    ) : (
                      <ChevronRight className="h-4 w-4 text-gray-500" />
                    )}
                  </button>

                  {/* Rule Info */}
                  <div>
                    <div className="flex items-center gap-2">
                      <span className="font-semibold text-gray-900">{rule.rule_name}</span>
                      <span className={`px-2 py-0.5 text-xs rounded ${getRuleTypeColor(rule.rule_type)}`}>
                        {getRuleTypeLabel(rule.rule_type)}
                      </span>
                      {!rule.is_active && (
                        <span className="px-2 py-0.5 text-xs rounded bg-gray-200 text-gray-600">
                          Inactive
                        </span>
                      )}
                    </div>
                    {rule.description && (
                      <p className="text-sm text-gray-500 mt-0.5">{rule.description}</p>
                    )}
                  </div>
                </div>

                <div className="flex items-center gap-4">
                  {/* Action */}
                  <div className="text-right">
                    <span className={`px-2 py-1 text-xs rounded ${getActionTypeColor(rule.action_type)}`}>
                      {rule.action_type === 'use_template' ? (
                        <span className="flex items-center gap-1">
                          <CheckCircle className="h-3 w-3" />
                          {rule.template_name || 'Use Template'}
                        </span>
                      ) : (
                        <span className="flex items-center gap-1">
                          <XCircle className="h-3 w-3" />
                          Skip
                        </span>
                      )}
                    </span>
                  </div>

                  {/* Matched Count */}
                  <div className="text-right min-w-[80px]">
                    <div className="text-lg font-bold text-blue-600">{matchedEntitiesCount}</div>
                    <div className="text-xs text-gray-500">entities</div>
                  </div>
                </div>
              </div>

              {/* Expanded Content */}
              {isExpanded && (
                <div className="border-t border-gray-200 p-4 space-y-4 bg-gray-50">
                  {/* Match Conditions */}
                  <div>
                    <h4 className="text-sm font-medium text-gray-700 mb-2 flex items-center gap-2">
                      <Filter className="h-4 w-4" />
                      Match Conditions
                    </h4>
                    {conditions.length > 0 ? (
                      <div className="flex flex-wrap gap-2">
                        {conditions.map((condition, i) => (
                          <span
                            key={i}
                            className="px-2 py-1 text-xs bg-blue-100 text-blue-800 rounded"
                          >
                            {condition}
                          </span>
                        ))}
                      </div>
                    ) : (
                      <span className="text-sm text-gray-500 italic">Matches all entities</span>
                    )}
                  </div>

                  {/* Affected Files */}
                  <div>
                    <h4 className="text-sm font-medium text-gray-700 mb-2 flex items-center gap-2">
                      <FileCode className="h-4 w-4" />
                      Affected Files ({affectedFiles.length > 10 ? '10+' : affectedFiles.length})
                    </h4>
                    {affectedFiles.length > 0 ? (
                      <div className="space-y-1 max-h-32 overflow-y-auto">
                        {affectedFiles.map((file, i) => (
                          <div key={i} className="text-xs text-gray-600 font-mono bg-white px-2 py-1 rounded">
                            {file}
                          </div>
                        ))}
                      </div>
                    ) : (
                      <span className="text-sm text-gray-500 italic">No files match this rule</span>
                    )}
                  </div>

                  {/* Sample Entities */}
                  <div>
                    <h4 className="text-sm font-medium text-gray-700 mb-2">
                      Sample Entities (First {Math.min(5, sampleEntities.length)})
                    </h4>
                    {sampleEntities.length > 0 ? (
                      <div className="overflow-x-auto">
                        <table className="min-w-full text-xs">
                          <thead className="bg-gray-100">
                            <tr>
                              <th className="px-2 py-1 text-left font-medium text-gray-600">Name</th>
                              <th className="px-2 py-1 text-left font-medium text-gray-600">Type</th>
                              <th className="px-2 py-1 text-left font-medium text-gray-600">File</th>
                              <th className="px-2 py-1 text-left font-medium text-gray-600">Markers</th>
                            </tr>
                          </thead>
                          <tbody className="bg-white divide-y divide-gray-100">
                            {sampleEntities.map((entity, i) => (
                              <tr key={i}>
                                <td className="px-2 py-1 font-mono">{entity.name}</td>
                                <td className="px-2 py-1">
                                  <span className="px-1.5 py-0.5 bg-purple-100 text-purple-800 rounded">
                                    {entity.type}
                                  </span>
                                </td>
                                <td className="px-2 py-1 text-gray-500 truncate max-w-[200px]">
                                  {(entity as any).filePath}
                                </td>
                                <td className="px-2 py-1">
                                  {entity.node_classifications && entity.node_classifications.length > 0 ? (
                                    <span className="text-green-700">
                                      [{entity.node_classifications.slice(0, 2).join(', ')}]
                                      {entity.node_classifications.length > 2 && '...'}
                                    </span>
                                  ) : (
                                    <span className="text-gray-400">-</span>
                                  )}
                                </td>
                              </tr>
                            ))}
                          </tbody>
                        </table>
                      </div>
                    ) : (
                      <span className="text-sm text-gray-500 italic">No entities match this rule</span>
                    )}
                  </div>

                  {/* Conflict Warning */}
                  {!rule.is_active && (
                    <div className="flex items-start gap-2 p-2 bg-amber-50 border border-amber-200 rounded">
                      <AlertTriangle className="h-4 w-4 text-amber-500 flex-shrink-0 mt-0.5" />
                      <span className="text-sm text-amber-700">
                        This rule is inactive and will be skipped during enrichment.
                      </span>
                    </div>
                  )}
                </div>
              )}
            </div>
          )
        })}
      </div>

      {/* Explanation Note */}
      <div className="mt-4 p-4 bg-blue-50 border border-blue-200 rounded-lg">
        <h4 className="text-sm font-medium text-blue-900 mb-2">How Rules Work</h4>
        <ul className="text-sm text-blue-700 space-y-1">
          <li>1. Rules are evaluated from lowest to highest priority number</li>
          <li>2. The first matching rule determines which template is used</li>
          <li>3. If no rule matches, the default template for the entity type is used</li>
          <li>4. Rules with action "Skip" will exclude matching entities from enrichment</li>
        </ul>
      </div>
    </div>
  )
}
