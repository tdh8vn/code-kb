// P9-040: EnrichmentConfigPanel - Left configuration panel with Classification and Enrichment tabs
// Shows Two-Step Enrichment Flow and provides configuration interface

import { useState, useCallback } from 'react'
import { EnrichmentFlowDiagram } from './EnrichmentFlowDiagram'
import { ClassificationTab } from './ClassificationTab'
import { EnrichmentTab } from './EnrichmentTab'
import type { HighlightState } from './index'
import { Tag, FileEdit } from 'lucide-react'

interface EnrichmentConfigPanelProps {
  projectId: string
  onHighlight: (state: HighlightState) => void
  onDataChange: () => void
  classificationTemplateCount: number
  enrichmentTemplateCount: number
  ruleCount: number
}

type TabType = 'classification' | 'enrichment'

export function EnrichmentConfigPanel({
  projectId,
  onHighlight,
  onDataChange,
  classificationTemplateCount,
  enrichmentTemplateCount,
  ruleCount,
}: EnrichmentConfigPanelProps) {
  const [activeTab, setActiveTab] = useState<TabType>('classification')

  // Handle hover events from child tabs (memoized for performance)
  const handleClassificationHover = useCallback((classification: string | null) => {
    onHighlight({
      templateId: null,
      ruleId: null,
      classification,
    })
  }, [onHighlight])

  const handleEnrichmentHover = useCallback((state: Partial<HighlightState>) => {
    onHighlight({
      templateId: state.templateId || null,
      ruleId: state.ruleId || null,
      classification: state.classification || null,
    })
  }, [onHighlight])

  return (
    <div className="h-full flex flex-col bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg overflow-hidden">
      {/* Flow Diagram Header */}
      <div className="p-4 border-b border-gray-200 dark:border-gray-700 bg-gradient-to-r from-purple-50 to-blue-50 dark:from-purple-900/20 dark:to-blue-900/20">
        <EnrichmentFlowDiagram
          classificationTemplateCount={classificationTemplateCount}
          enrichmentTemplateCount={enrichmentTemplateCount}
          ruleCount={ruleCount}
          activeStep={activeTab}
        />
      </div>

      {/* Tab Switcher */}
      <div className="border-b border-gray-200 dark:border-gray-700 bg-gray-50 dark:bg-gray-900">
        <nav className="flex" role="tablist" aria-label="Enrichment configuration tabs">
          <button
            role="tab"
            aria-selected={activeTab === 'classification'}
            aria-controls="classification-panel"
            onClick={() => setActiveTab('classification')}
            className={`flex-1 flex items-center justify-center gap-2 px-4 py-3 text-sm font-medium border-b-2 transition-colors ${
              activeTab === 'classification'
                ? 'border-purple-500 text-purple-600 dark:text-purple-400 bg-white dark:bg-gray-800'
                : 'border-transparent text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-200'
            }`}
          >
            <Tag className="h-4 w-4" />
            <span>Classification</span>
            <span className="px-1.5 py-0.5 text-xs bg-purple-100 dark:bg-purple-900 text-purple-700 dark:text-purple-300 rounded-full">
              {classificationTemplateCount}
            </span>
          </button>

          <button
            role="tab"
            aria-selected={activeTab === 'enrichment'}
            aria-controls="enrichment-panel"
            onClick={() => setActiveTab('enrichment')}
            className={`flex-1 flex items-center justify-center gap-2 px-4 py-3 text-sm font-medium border-b-2 transition-colors ${
              activeTab === 'enrichment'
                ? 'border-blue-500 text-blue-600 dark:text-blue-400 bg-white dark:bg-gray-800'
                : 'border-transparent text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-200'
            }`}
          >
            <FileEdit className="h-4 w-4" />
            <span>Enrichment</span>
            <span className="px-1.5 py-0.5 text-xs bg-blue-100 dark:bg-blue-900 text-blue-700 dark:text-blue-300 rounded-full">
              {enrichmentTemplateCount}
            </span>
          </button>
        </nav>
      </div>

      {/* Tab Content */}
      <div className="flex-1 overflow-y-auto p-4">
        <div
          id="classification-panel"
          role="tabpanel"
          aria-labelledby="classification-tab"
          hidden={activeTab !== 'classification'}
        >
          {activeTab === 'classification' && (
            <ClassificationTab
              projectId={projectId}
              onHover={handleClassificationHover}
              onDataChange={onDataChange}
            />
          )}
        </div>

        <div
          id="enrichment-panel"
          role="tabpanel"
          aria-labelledby="enrichment-tab"
          hidden={activeTab !== 'enrichment'}
        >
          {activeTab === 'enrichment' && (
            <EnrichmentTab
              projectId={projectId}
              onHover={handleEnrichmentHover}
              onDataChange={onDataChange}
            />
          )}
        </div>
      </div>
    </div>
  )
}
