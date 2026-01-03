/**
 * SelectiveEnrichmentPanel Component
 *
 * Panel for running selective enrichment after initial enrichment is complete.
 * Allows users to:
 * - Run individual classification templates
 * - Run individual enrichment rules
 * - Re-run all enrichment
 * - Preview affected entities before execution
 */

import { useState, useEffect } from 'react'
import {
  Play,
  Eye,
  RefreshCw,
  Tags,
  FileCode,
  FolderOpen,
  AlertTriangle,
  Loader2,
  X,
} from 'lucide-react'
import { Button, Input } from '@/components/ui'
import { SelectiveJobProgressModal } from './SelectiveJobProgress'
import { classificationTemplatesApi } from '@/services/api/classification-templates'
import { enrichmentRulesApi } from '@/services/api/enrichment-rules'
import { graphApi } from '@/services/api/graph'
import {
  useRunClassificationTemplate,
  useRunEnrichmentRule,
  useRunAllEnrichment,
  usePreviewEnrichment,
} from '@/hooks/useSelectiveEnrichment'
import type { SelectiveJobType, EntityFilter, PreviewEnrichmentResponse } from '@/types/selective-enrichment'
import type { ClassificationTemplateInfo } from '@/types/node-classification'
import type { EnrichmentRule } from '@/types/enrichment-rule'

interface SelectiveEnrichmentPanelProps {
  projectId: string
  projectStatus: string
  onJobStarted?: (jobId: string) => void
}

export function SelectiveEnrichmentPanel({
  projectId,
  projectStatus,
  onJobStarted,
}: SelectiveEnrichmentPanelProps) {
  // Mode selection
  const [mode, setMode] = useState<SelectiveJobType>('classification_template')

  // Template/Rule selection
  const [templates, setTemplates] = useState<ClassificationTemplateInfo[]>([])
  const [rules, setRules] = useState<EnrichmentRule[]>([])
  const [selectedTemplateId, setSelectedTemplateId] = useState<string>('')
  const [selectedRuleId, setSelectedRuleId] = useState<string>('')
  const [isLoadingOptions, setIsLoadingOptions] = useState(true)

  // P9-041: Graph-based definition types for filtering suggestions
  const [graphDefinitionTypes, setGraphDefinitionTypes] = useState<string[]>([])

  // Filter options
  const [filter, setFilter] = useState<EntityFilter>({})
  const [nodeTypesInput, setNodeTypesInput] = useState('')
  const [filePathsInput, setFilePathsInput] = useState('')

  // Options
  const [forceOverride, setForceOverride] = useState(false)

  // Preview state
  const [previewResult, setPreviewResult] = useState<PreviewEnrichmentResponse | null>(null)
  const [showPreview, setShowPreview] = useState(false)

  // Active job tracking
  const [activeJobId, setActiveJobId] = useState<string | null>(null)
  const [showJobModal, setShowJobModal] = useState(false)

  // Mutations
  const runTemplateMutation = useRunClassificationTemplate()
  const runRuleMutation = useRunEnrichmentRule()
  const runAllMutation = useRunAllEnrichment()
  const previewMutation = usePreviewEnrichment()

  // Load templates, rules, and graph-based definition types
  useEffect(() => {
    async function loadOptions() {
      setIsLoadingOptions(true)
      try {
        const [templatesData, rulesData, statsData] = await Promise.all([
          classificationTemplatesApi.list(projectId),
          enrichmentRulesApi.list(projectId),
          graphApi.getStats(projectId),
        ])
        setTemplates(templatesData)
        setRules(rulesData)

        // P9-041: Extract definition_types from graph stats
        const defTypes = statsData.nodes_by_type
          .map(n => n.definition_type ?? n.node_type)
          .filter((t): t is string => Boolean(t))
        setGraphDefinitionTypes([...new Set(defTypes)].sort())

        // Select first template by default
        if (templatesData.length > 0 && !selectedTemplateId) {
          setSelectedTemplateId(templatesData[0].id)
        }
        // Select first rule by default
        if (rulesData.length > 0 && !selectedRuleId) {
          setSelectedRuleId(rulesData[0].id)
        }
      } catch (error) {
        console.error('Failed to load templates/rules:', error)
      } finally {
        setIsLoadingOptions(false)
      }
    }
    loadOptions()
  }, [projectId])

  // Parse filter inputs
  useEffect(() => {
    const newFilter: EntityFilter = {}
    if (nodeTypesInput.trim()) {
      newFilter.node_types = nodeTypesInput.split(',').map(s => s.trim()).filter(Boolean)
    }
    if (filePathsInput.trim()) {
      newFilter.file_paths = filePathsInput.split(',').map(s => s.trim()).filter(Boolean)
    }
    setFilter(newFilter)
  }, [nodeTypesInput, filePathsInput])

  // Check if project is in valid state
  const canRunEnrichment = projectStatus === 'Enriched' || projectStatus === 'Indexed'

  if (!canRunEnrichment) {
    return (
      <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-4">
        <div className="flex items-start gap-3">
          <AlertTriangle className="h-5 w-5 text-yellow-500 flex-shrink-0 mt-0.5" />
          <div>
            <h4 className="text-sm font-medium text-yellow-900">Selective Enrichment Not Available</h4>
            <p className="text-sm text-yellow-700 mt-1">
              Selective enrichment is only available after the project has been indexed and enriched.
              Current status: <span className="font-medium">{projectStatus}</span>
            </p>
          </div>
        </div>
      </div>
    )
  }

  const handlePreview = async () => {
    try {
      const result = await previewMutation.mutateAsync({
        projectId,
        options: {
          job_type: mode,
          template_id: mode === 'classification_template' ? selectedTemplateId : undefined,
          rule_id: mode === 'enrichment_rule' ? selectedRuleId : undefined,
          filter: Object.keys(filter).length > 0 ? filter : undefined,
          force_override: forceOverride,
        },
      })
      setPreviewResult(result)
      setShowPreview(true)
    } catch (error) {
      console.error('Preview failed:', error)
    }
  }

  const handleRun = async () => {
    try {
      let job

      if (mode === 'classification_template') {
        job = await runTemplateMutation.mutateAsync({
          projectId,
          templateId: selectedTemplateId,
          options: {
            filter: Object.keys(filter).length > 0 ? filter : undefined,
            force_override: forceOverride,
          },
        })
      } else if (mode === 'enrichment_rule') {
        job = await runRuleMutation.mutateAsync({
          projectId,
          ruleId: selectedRuleId,
          options: {
            filter: Object.keys(filter).length > 0 ? filter : undefined,
            force_override: forceOverride,
          },
        })
      } else {
        job = await runAllMutation.mutateAsync({
          projectId,
          options: {
            filter: Object.keys(filter).length > 0 ? filter : undefined,
            force_override: forceOverride,
            include_classification: true,
            include_enrichment: true,
          },
        })
      }

      setActiveJobId(job.id)
      setShowJobModal(true)
      onJobStarted?.(job.id)
    } catch (error) {
      console.error('Failed to start job:', error)
    }
  }

  const isLoading = runTemplateMutation.isPending || runRuleMutation.isPending || runAllMutation.isPending

  const selectedTemplate = templates.find(t => t.id === selectedTemplateId)
  const selectedRule = rules.find(r => r.id === selectedRuleId)

  return (
    <div className="bg-white rounded-lg border border-gray-200 overflow-hidden">
      {/* Header */}
      <div className="px-4 py-3 border-b border-gray-200 bg-gray-50">
        <h3 className="text-sm font-medium text-gray-900 flex items-center gap-2">
          <RefreshCw className="h-4 w-4" />
          Selective Enrichment
        </h3>
        <p className="text-xs text-gray-500 mt-0.5">
          Run specific templates or rules to update enrichment
        </p>
      </div>

      {/* Mode Selection */}
      <div className="p-4 border-b border-gray-100">
        <label className="block text-sm font-medium text-gray-700 mb-2">
          What do you want to run?
        </label>
        <div className="flex gap-2">
          <ModeButton
            active={mode === 'classification_template'}
            onClick={() => setMode('classification_template')}
            icon={Tags}
            label="Classification Template"
          />
          <ModeButton
            active={mode === 'enrichment_rule'}
            onClick={() => setMode('enrichment_rule')}
            icon={FileCode}
            label="Enrichment Rule"
          />
          <ModeButton
            active={mode === 'all'}
            onClick={() => setMode('all')}
            icon={RefreshCw}
            label="Run All"
          />
        </div>
      </div>

      {/* Template/Rule Selection */}
      {mode !== 'all' && (
        <div className="p-4 border-b border-gray-100">
          {isLoadingOptions ? (
            <div className="flex items-center gap-2 text-gray-500 text-sm">
              <Loader2 className="h-4 w-4 animate-spin" />
              Loading options...
            </div>
          ) : mode === 'classification_template' ? (
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Select Classification Template
              </label>
              {templates.length === 0 ? (
                <p className="text-sm text-gray-500">No classification templates available</p>
              ) : (
                <select
                  value={selectedTemplateId}
                  onChange={(e) => setSelectedTemplateId(e.target.value)}
                  className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:ring-2 focus:ring-blue-500 focus:border-blue-500"
                >
                  {templates.map((template) => (
                    <option key={template.id} value={template.id}>
                      {template.template_name} ({template.node_type}) {template.is_active ? '(Active)' : ''}
                    </option>
                  ))}
                </select>
              )}
              {selectedTemplate && (
                <p className="text-xs text-gray-500 mt-1">
                  Applies to: {selectedTemplate.node_type}
                </p>
              )}
            </div>
          ) : (
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Select Enrichment Rule
              </label>
              {rules.length === 0 ? (
                <p className="text-sm text-gray-500">No enrichment rules available</p>
              ) : (
                <select
                  value={selectedRuleId}
                  onChange={(e) => setSelectedRuleId(e.target.value)}
                  className="w-full px-3 py-2 border border-gray-300 rounded-lg text-sm focus:ring-2 focus:ring-blue-500 focus:border-blue-500"
                >
                  {rules.map((rule) => (
                    <option key={rule.id} value={rule.id}>
                      {rule.rule_name} - Priority {rule.priority} {rule.is_active ? '(Active)' : '(Inactive)'}
                    </option>
                  ))}
                </select>
              )}
              {selectedRule && (
                <p className="text-xs text-gray-500 mt-1">
                  {selectedRule.description || 'No description'}
                </p>
              )}
            </div>
          )}
        </div>
      )}

      {/* Filter Options */}
      <div className="p-4 border-b border-gray-100">
        <div className="flex items-center gap-2 mb-3">
          <FolderOpen className="h-4 w-4 text-gray-400" />
          <label className="text-sm font-medium text-gray-700">Filters (Optional)</label>
        </div>

        <div className="grid grid-cols-2 gap-4">
          <div>
            <label className="block text-xs text-gray-500 mb-1">
              Node Types (comma-separated)
            </label>
            <Input
              value={nodeTypesInput}
              onChange={(e) => setNodeTypesInput(e.target.value)}
              placeholder="e.g., Class, Method"
              className="text-sm"
            />
            {graphDefinitionTypes.length > 0 && (
              <p className="text-xs text-gray-400 mt-1">
                Available: {graphDefinitionTypes.slice(0, 5).join(', ')}
                {graphDefinitionTypes.length > 5 && ` (+${graphDefinitionTypes.length - 5} more)`}
              </p>
            )}
          </div>
          <div>
            <label className="block text-xs text-gray-500 mb-1">
              File Paths (glob patterns)
            </label>
            <Input
              value={filePathsInput}
              onChange={(e) => setFilePathsInput(e.target.value)}
              placeholder="e.g., src/controllers/**"
              className="text-sm"
            />
          </div>
        </div>

        <div className="mt-3">
          <label className="flex items-center gap-2 text-sm text-gray-600 cursor-pointer">
            <input
              type="checkbox"
              checked={forceOverride}
              onChange={(e) => setForceOverride(e.target.checked)}
              className="rounded border-gray-300"
            />
            Force override (re-process already enriched entities)
          </label>
        </div>
      </div>

      {/* Preview Section */}
      {showPreview && previewResult && (
        <div className="p-4 border-b border-gray-100 bg-blue-50">
          <div className="flex items-start justify-between">
            <div>
              <h4 className="text-sm font-medium text-blue-900">Preview Results</h4>
              <div className="mt-2 grid grid-cols-3 gap-4 text-sm">
                <div>
                  <span className="text-blue-700">Total Matched:</span>{' '}
                  <span className="font-medium">{previewResult.summary.total_matched}</span>
                </div>
                <div>
                  <span className="text-blue-700">Will Process:</span>{' '}
                  <span className="font-medium text-green-700">{previewResult.summary.will_be_processed}</span>
                </div>
                <div>
                  <span className="text-blue-700">Will Skip:</span>{' '}
                  <span className="font-medium text-yellow-700">{previewResult.summary.will_be_skipped}</span>
                </div>
              </div>
              <div className="mt-2 text-sm text-blue-700">
                Estimated Cost: <span className="font-medium">${previewResult.estimated_cost.toFixed(4)}</span>
                {' • '}
                Estimated Time: <span className="font-medium">{Math.ceil(previewResult.estimated_time_seconds / 60)} min</span>
              </div>
            </div>
            <button onClick={() => setShowPreview(false)} className="text-blue-600 hover:text-blue-800">
              <X className="h-4 w-4" />
            </button>
          </div>

          {/* Sample Entities */}
          {previewResult.affected_entities.length > 0 && (
            <div className="mt-3">
              <p className="text-xs text-blue-600 mb-1">Sample entities:</p>
              <div className="max-h-32 overflow-y-auto space-y-1">
                {previewResult.affected_entities.slice(0, 5).map((entity, idx) => (
                  <div key={idx} className="text-xs bg-white rounded px-2 py-1 border border-blue-100">
                    <span className="font-mono">{entity.entity_name}</span>
                    <span className="text-gray-500 ml-2">({entity.entity_type})</span>
                    {entity.will_be_processed ? (
                      <span className="text-green-600 ml-2">Will process</span>
                    ) : (
                      <span className="text-yellow-600 ml-2">Skip: {entity.skip_reason}</span>
                    )}
                  </div>
                ))}
                {previewResult.affected_entities.length > 5 && (
                  <p className="text-xs text-gray-500">
                    ... and {previewResult.affected_entities.length - 5} more
                  </p>
                )}
              </div>
            </div>
          )}
        </div>
      )}

      {/* Actions */}
      <div className="p-4 bg-gray-50 flex items-center justify-between">
        <Button
          variant="outline"
          size="sm"
          onClick={handlePreview}
          loading={previewMutation.isPending}
          disabled={mode === 'classification_template' && !selectedTemplateId ||
                    mode === 'enrichment_rule' && !selectedRuleId}
        >
          <Eye className="h-4 w-4 mr-1" />
          Preview
        </Button>

        <Button
          size="sm"
          onClick={handleRun}
          loading={isLoading}
          disabled={mode === 'classification_template' && !selectedTemplateId ||
                    mode === 'enrichment_rule' && !selectedRuleId}
        >
          <Play className="h-4 w-4 mr-1" />
          {mode === 'all' ? 'Run All Enrichment' : 'Run Selected'}
        </Button>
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

// ============================================================================
// HELPER COMPONENTS
// ============================================================================

interface ModeButtonProps {
  active: boolean
  onClick: () => void
  icon: React.ComponentType<{ className?: string }>
  label: string
}

function ModeButton({ active, onClick, icon: Icon, label }: ModeButtonProps) {
  return (
    <button
      onClick={onClick}
      className={`flex-1 px-3 py-2 text-sm rounded-lg border transition-colors ${
        active
          ? 'bg-blue-50 border-blue-200 text-blue-700'
          : 'bg-white border-gray-200 text-gray-600 hover:bg-gray-50'
      }`}
    >
      <div className="flex items-center justify-center gap-2">
        <Icon className="h-4 w-4" />
        <span>{label}</span>
      </div>
    </button>
  )
}
