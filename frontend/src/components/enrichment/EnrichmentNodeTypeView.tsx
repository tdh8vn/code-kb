import { useState } from 'react'
import { ChevronDown, ChevronRight, FileCode, DollarSign, Clock, Cpu, AlertTriangle, CheckCircle, XCircle } from 'lucide-react'
import type { EnrichmentPlan } from '@/types/enrichment'
import type { HighlightState } from './EnrichmentPlanViewer'
import { Button } from '@/components/ui'

interface EnrichmentNodeTypeViewProps {
  plan: EnrichmentPlan
  highlightState?: HighlightState
  onConfigureTemplate?: (entityType: string) => void
  onManageRules?: () => void
}

export function EnrichmentNodeTypeView({ plan, highlightState: _highlightState, onConfigureTemplate, onManageRules }: EnrichmentNodeTypeViewProps) {
  const [expandedTypes, setExpandedTypes] = useState<Set<string>>(new Set(['Class', 'Method']))

  const toggleType = (type: string) => {
    const next = new Set(expandedTypes)
    if (next.has(type)) {
      next.delete(type)
    } else {
      next.add(type)
    }
    setExpandedTypes(next)
  }

  const formatNumber = (num: number) => {
    if (num >= 1000000) return `${(num / 1000000).toFixed(1)}M`
    if (num >= 1000) return `${(num / 1000).toFixed(1)}K`
    return num.toString()
  }

  const formatCurrency = (amount: number) => `$${amount.toFixed(2)}`

  return (
    <div className="space-y-4">
      {/* Summary Cards */}
      <div className="grid grid-cols-3 gap-4 mb-6">
        <div className="bg-white rounded-lg border border-gray-200 p-4">
          <div className="flex items-center gap-2 text-gray-500 mb-1">
            <Cpu className="h-4 w-4" />
            <span className="text-xs">Total Entities</span>
          </div>
          <div className="text-2xl font-bold text-gray-900">
            {formatNumber(plan.total_entities)}
          </div>
          <div className="text-xs text-gray-500">Classes, Methods, Modules</div>
        </div>

        <div className="bg-white rounded-lg border border-gray-200 p-4">
          <div className="flex items-center gap-2 text-gray-500 mb-1">
            <DollarSign className="h-4 w-4" />
            <span className="text-xs">Estimated Cost</span>
          </div>
          <div className="text-2xl font-bold text-blue-700">
            {formatCurrency(plan.total_cost)}
          </div>
          <div className="text-xs text-gray-500">for LLM enrichment</div>
        </div>

        <div className="bg-white rounded-lg border border-gray-200 p-4">
          <div className="flex items-center gap-2 text-gray-500 mb-1">
            <Clock className="h-4 w-4" />
            <span className="text-xs">Est. Time</span>
          </div>
          <div className="text-2xl font-bold text-gray-900">
            {plan.estimated_time_minutes}
          </div>
          <div className="text-xs text-gray-500">minutes</div>
        </div>
      </div>

      {/* Entity Types */}
      {plan.entity_types.map((entityType) => {
        const isExpanded = expandedTypes.has(entityType.type)
        const hasTemplate = !!entityType.active_template
        const hasConflicts = entityType.rule_conflicts > 0
        const coverage = entityType.entities_count > 0
          ? Math.round((entityType.entities_with_template / entityType.entities_count) * 100)
          : 0

        return (
          <div key={entityType.type} className="bg-white rounded-lg border border-gray-200">
            {/* Header */}
            <div
              className="flex items-center justify-between p-4 cursor-pointer hover:bg-gray-50"
              onClick={() => toggleType(entityType.type)}
            >
              <div className="flex items-center gap-3">
                <button className="p-1 hover:bg-gray-200 rounded">
                  {isExpanded ? (
                    <ChevronDown className="h-4 w-4 text-gray-500" />
                  ) : (
                    <ChevronRight className="h-4 w-4 text-gray-500" />
                  )}
                </button>

                <div className="flex items-center gap-2">
                  <FileCode className="h-5 w-5 text-blue-500" />
                  <span className="font-semibold text-gray-900">{entityType.type}s</span>
                  <span className="text-sm text-gray-500">({formatNumber(entityType.entities_count)} total)</span>
                </div>
              </div>

              <div className="flex items-center gap-4">
                {/* Status Indicators - P9-031: Show count of active templates */}
                {hasTemplate ? (
                  <div className="flex items-center gap-1 text-green-600">
                    <CheckCircle className="h-4 w-4" />
                    <span className="text-sm">
                      {entityType.active_templates && entityType.active_templates.length > 1
                        ? `${entityType.active_templates.length} templates`
                        : entityType.active_template?.template_name}
                    </span>
                  </div>
                ) : (
                  <div className="flex items-center gap-1 text-red-600">
                    <XCircle className="h-4 w-4" />
                    <span className="text-sm">No Template</span>
                  </div>
                )}

                {hasConflicts && (
                  <div className="flex items-center gap-1 text-amber-600">
                    <AlertTriangle className="h-4 w-4" />
                    <span className="text-sm">{entityType.rule_conflicts} conflicts</span>
                  </div>
                )}

                {/* Coverage Badge */}
                <div className={`text-xs px-2 py-1 rounded-full ${
                  coverage >= 80 ? 'bg-green-100 text-green-800' :
                  coverage >= 50 ? 'bg-amber-100 text-amber-800' :
                  'bg-red-100 text-red-800'
                }`}>
                  {coverage}% coverage
                </div>

                {/* Cost */}
                <div className="text-sm font-medium text-gray-900">
                  {formatCurrency(entityType.estimated_cost)}
                </div>
              </div>
            </div>

            {/* Expanded Content */}
            {isExpanded && (
              <div className="border-t border-gray-200 p-4 space-y-4">
                {hasTemplate ? (
                  <>
                    {/* P9-031: Template Details - Show all active templates */}
                    <div className="bg-blue-50 rounded-lg p-3">
                      <h4 className="text-sm font-medium text-blue-900 mb-2">
                        Active Templates ({entityType.active_templates?.length || 1})
                      </h4>

                      {/* Show all active templates if available, fallback to single template */}
                      <div className="space-y-3">
                        {(entityType.active_templates && entityType.active_templates.length > 0
                          ? entityType.active_templates
                          : entityType.active_template ? [entityType.active_template] : []
                        ).map((template, index) => (
                          <div key={template.id} className={`${index > 0 ? 'pt-3 border-t border-blue-200' : ''}`}>
                            <div className="flex items-center justify-between mb-2">
                              <span className="text-sm font-medium text-blue-900">
                                {template.template_name}
                              </span>
                              <div className="flex items-center gap-2">
                                <span className="text-xs bg-blue-200 text-blue-800 px-2 py-0.5 rounded">
                                  Priority: {template.priority}
                                </span>
                                {template.has_conditions && (
                                  <span className="text-xs bg-purple-200 text-purple-800 px-2 py-0.5 rounded">
                                    Conditional
                                  </span>
                                )}
                              </div>
                            </div>

                            <div className="grid grid-cols-2 gap-4 text-sm">
                              <div>
                                <span className="text-blue-700">Version:</span>
                                <span className="ml-2 text-blue-900">{template.template_version}</span>
                              </div>
                              <div>
                                <span className="text-blue-700">Fields:</span>
                                <span className="ml-2 text-blue-900">
                                  {template.field_count || 0} fields
                                </span>
                              </div>
                            </div>

                            {template.condition_summary && (
                              <div className="mt-2 text-xs text-purple-700 bg-purple-50 px-2 py-1 rounded">
                                Match: {template.condition_summary}
                              </div>
                            )}

                            {template.description && (
                              <div className="mt-2 text-xs text-gray-600 italic">
                                {template.description}
                              </div>
                            )}
                          </div>
                        ))}
                      </div>
                    </div>

                    {/* Rule Matching */}
                    <div>
                      <h4 className="text-sm font-medium text-gray-700 mb-2">Template Resolution</h4>
                      <div className="space-y-2">
                        {entityType.matched_rules?.map((rule) => (
                          <div key={rule.id} className={`flex items-center gap-2 p-2 rounded border ${
                            rule.is_selected ? 'bg-green-50 border-green-200' :
                            rule.matches ? 'bg-amber-50 border-amber-200' :
                            'bg-gray-50 border-gray-200'
                          }`}>
                            <span className="text-xs text-gray-500 w-20">Rule #{rule.priority}</span>
                            <span className="flex-1 text-sm">
                              {/* V2: Prefer definition_type over node_type */}
                              {rule.path_pattern || (rule as any).definition_type || rule.node_type || 'Default'}
                            </span>
                            <span className={`text-xs px-2 py-1 rounded ${
                              rule.is_selected ? 'bg-green-200 text-green-800' :
                              rule.matches && rule.is_active ? 'bg-blue-200 text-blue-800' :
                              rule.matches && !rule.is_active ? 'bg-red-200 text-red-800' :
                              'bg-gray-200 text-gray-600'
                            }`}>
                              {rule.is_selected ? 'SELECTED' :
                               rule.matches && rule.is_active ? 'ACTIVE' :
                               rule.matches && !rule.is_active ? 'INACTIVE' :
                               'NO MATCH'}
                            </span>
                            {rule.template_name && (
                              <span className="text-xs text-gray-600">→ {rule.template_name}</span>
                            )}
                          </div>
                        ))}
                      </div>
                    </div>

                    {/* Action Buttons */}
                    <div className="flex gap-2">
                      <Button
                        variant="outline"
                        size="sm"
                        onClick={(e) => {
                          e.stopPropagation()
                          onConfigureTemplate?.(entityType.type)
                        }}
                      >
                        Configure Template
                      </Button>
                      <Button
                        variant="outline"
                        size="sm"
                        onClick={(e) => {
                          e.stopPropagation()
                          onManageRules?.()
                        }}
                      >
                        Manage Rules
                      </Button>
                    </div>
                  </>
                ) : (
                  <div className="bg-amber-50 border border-amber-200 rounded-lg p-4 text-center">
                    <AlertTriangle className="h-8 w-8 text-amber-500 mx-auto mb-2" />
                    <h4 className="text-sm font-medium text-amber-900 mb-1">No Template Configured</h4>
                    <p className="text-sm text-amber-700 mb-3">
                      {entityType.entities_count} {entityType.type.toLowerCase()} entities will be skipped during enrichment.
                    </p>
                    <Button
                      size="sm"
                      onClick={(e) => {
                        e.stopPropagation()
                        onConfigureTemplate?.(entityType.type)
                      }}
                    >
                      Create Template
                    </Button>
                  </div>
                )}

                {/* Statistics */}
                <div className="grid grid-cols-3 gap-4 text-sm">
                  <div className="text-center p-2 bg-gray-50 rounded">
                    <div className="font-semibold text-gray-900">{entityType.entities_with_template}</div>
                    <div className="text-gray-500">With Template</div>
                  </div>
                  <div className="text-center p-2 bg-gray-50 rounded">
                    <div className="font-semibold text-amber-600">{entityType.entities_skipped}</div>
                    <div className="text-gray-500">Will be Skipped</div>
                  </div>
                  <div className="text-center p-2 bg-gray-50 rounded">
                    <div className="font-semibold text-blue-600">{formatNumber(entityType.estimated_tokens)}</div>
                    <div className="text-gray-500">Tokens</div>
                  </div>
                </div>
              </div>
            )}
          </div>
        )
      })}
    </div>
  )
}