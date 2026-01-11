import { useState } from 'react'
import { Settings, FolderTree, Layers, AlertTriangle, Info, ListOrdered } from 'lucide-react'
import { EnrichmentNodeTypeView } from './EnrichmentNodeTypeView'
import { EnrichmentFileTreeView } from './EnrichmentFileTreeView'
import { EnrichmentRulesView } from './EnrichmentRulesView'
import type { EnrichmentPlan } from '@/types/enrichment'
import { Button } from '@/components/ui'

// P9-040: HighlightState for real-time preview highlighting
export interface HighlightState {
  templateId: string | null
  ruleId: string | null
  classification: string | null
}

interface EnrichmentPlanViewerProps {
  plan: EnrichmentPlan
  projectId?: string
  highlightState?: HighlightState
  onStartEnrichment?: () => void
  onConfigureTemplate?: (entityType: string) => void
  onManageRules?: () => void
  onManageTemplates?: () => void
  isStartingEnrichment?: boolean
}

export function EnrichmentPlanViewer({
  plan,
  projectId,
  highlightState,
  onStartEnrichment,
  onConfigureTemplate,
  onManageRules,
  onManageTemplates,
  isStartingEnrichment
}: EnrichmentPlanViewerProps) {
  const [activeTab, setActiveTab] = useState<'node-type' | 'file-tree' | 'rules'>('node-type')

  const tabs = [
    {
      id: 'node-type' as const,
      label: 'By Entity Types',
      icon: Layers,
      description: 'View enrichment by Classes, Methods, and Modules'
    },
    {
      id: 'file-tree' as const,
      label: 'By File Tree',
      icon: FolderTree,
      description: 'View enrichment by project file structure'
    },
    {
      id: 'rules' as const,
      label: 'By Rules',
      icon: ListOrdered,
      description: 'View enrichment rules execution order and affected entities'
    }
  ]

  // P9-031: Check for issues - no templates or rule conflicts
  const hasIssues = plan.entity_types.some(type =>
    (!type.active_template && (!type.active_templates || type.active_templates.length === 0)) ||
    type.rule_conflicts > 0
  )

  return (
    <div className="space-y-4">
      {/* Alert for Issues */}
      {hasIssues && (
        <div className="bg-amber-50 border border-amber-200 rounded-lg p-4">
          <div className="flex items-start gap-3">
            <AlertTriangle className="h-5 w-5 text-amber-500 flex-shrink-0 mt-0.5" />
            <div className="flex-1">
              <h4 className="text-sm font-medium text-amber-900">Configuration Issues Detected</h4>
              <ul className="text-sm text-amber-700 mt-1 space-y-1">
                {plan.entity_types.filter(type =>
                  !type.active_template && (!type.active_templates || type.active_templates.length === 0)
                ).map(type => (
                  <li key={type.type}>
                    • No template configured for {type.type}s ({type.entities_count} entities will be skipped)
                  </li>
                ))}
                {plan.entity_types.filter(type => type.rule_conflicts > 0).map(type => (
                  <li key={type.type}>
                    • {type.rule_conflicts} rule conflicts for {type.type}s
                  </li>
                ))}
              </ul>
            </div>
            <Button
              variant="outline"
              size="sm"
              onClick={onManageTemplates}
            >
              Fix Issues
            </Button>
          </div>
        </div>
      )}

      {/* Tab Navigation */}
      <div className="bg-white rounded-lg border border-gray-200">
        <div className="border-b border-gray-200">
          <nav className="flex -mb-px">
            {tabs.map((tab) => {
              const isActive = activeTab === tab.id
              return (
                <button
                  key={tab.id}
                  onClick={() => setActiveTab(tab.id)}
                  className={`flex items-center gap-2 px-4 py-3 border-b-2 font-medium text-sm ${
                    isActive
                      ? 'border-blue-500 text-blue-600'
                      : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
                  }`}
                >
                  <tab.icon className="h-4 w-4" />
                  {tab.label}
                </button>
              )
            })}
          </nav>
        </div>

        {/* Tab Content */}
        <div className="p-4">
          {tabs.find(tab => tab.id === activeTab)?.description && (
            <div className="mb-4 flex items-start gap-2 text-sm text-gray-500">
              <Info className="h-4 w-4 flex-shrink-0 mt-0.5" />
              <span>{tabs.find(tab => tab.id === activeTab)?.description}</span>
            </div>
          )}

          {activeTab === 'node-type' && (
            <EnrichmentNodeTypeView
              plan={plan}
              highlightState={highlightState}
              onConfigureTemplate={onConfigureTemplate}
              onManageRules={onManageRules}
            />
          )}

          {activeTab === 'file-tree' && (
            <EnrichmentFileTreeView
              plan={plan}
              highlightState={highlightState}
              showSkippedEntities={false}
            />
          )}

          {activeTab === 'rules' && projectId && (
            <EnrichmentRulesView
              plan={plan}
              projectId={projectId}
              highlightState={highlightState}
              onManageRules={onManageRules}
            />
          )}

          {activeTab === 'rules' && !projectId && (
            <div className="text-center py-8 text-gray-500">
              Project ID is required to view rules.
            </div>
          )}
        </div>
      </div>

      {/* Cost Summary */}
      <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
        <div className="flex items-center justify-between">
          <div>
            <h4 className="text-sm font-medium text-blue-900">Enrichment Summary</h4>
            <p className="text-sm text-blue-700 mt-1">
              {plan.total_entities} entities will be enriched across {plan.entity_types.length} entity types
            </p>
          </div>
          <div className="text-right">
            <div className="text-2xl font-bold text-blue-900">
              ${plan.total_cost.toFixed(2)}
            </div>
            <div className="text-sm text-blue-700">
              Estimated cost • ~{plan.estimated_time_minutes} min
            </div>
          </div>
        </div>
      </div>

      {/* Action Buttons */}
      <div className="flex items-center justify-between">
        <div className="flex gap-2">
          <Button
            variant="outline"
            onClick={onManageTemplates}
          >
            <Settings className="h-4 w-4 mr-2" />
            Manage Templates
          </Button>
          <Button
            variant="outline"
            onClick={onManageRules}
          >
            Manage Rules
          </Button>
        </div>

        <Button
          onClick={onStartEnrichment}
          disabled={isStartingEnrichment || plan.total_entities === 0}
          loading={isStartingEnrichment}
        >
          {isStartingEnrichment ? 'Starting Enrichment...' : 'Start Enrichment'}
        </Button>
      </div>
    </div>
  )
}