// Parser Config Panel component for Index Plan page
// Tab container for Custom Rules and Dynamic Node Types

import { useState, useCallback } from 'react'
import { FileCode2, Layers, Settings2 } from 'lucide-react'
import { CustomRulesTab } from './CustomRulesTab'
import { DynamicNodesTab } from './DynamicNodesTab'
import { useProjectRules } from '@/hooks/useProjectRules'
import { useDynamicNodeTypes } from '@/hooks/useDynamicNodeTypes'

type ConfigTab = 'custom-rules' | 'dynamic-nodes'

interface ParserConfigPanelProps {
  projectId: string
  /** Called when hovering over a rule - pass patterns for highlighting */
  onRuleHover: (patterns: string[] | null, type: 'custom' | 'dynamic' | null) => void
  /** Called when rules are created/updated/deleted */
  onRulesChange: () => void
}

export function ParserConfigPanel({
  projectId,
  onRuleHover,
  onRulesChange,
}: ParserConfigPanelProps) {
  const [activeTab, setActiveTab] = useState<ConfigTab>('custom-rules')

  // Fetch counts for tab badges
  const { data: projectRules = [] } = useProjectRules(projectId)
  const { data: dynamicNodeTypes = [] } = useDynamicNodeTypes(projectId)

  const customRulesCount = projectRules.length
  const dynamicNodesCount = dynamicNodeTypes.length

  // Handle hover with type info
  const handleCustomRuleHover = useCallback((patterns: string[] | null) => {
    onRuleHover(patterns, patterns ? 'custom' : null)
  }, [onRuleHover])

  const handleDynamicNodeHover = useCallback((patterns: string[] | null) => {
    onRuleHover(patterns, patterns ? 'dynamic' : null)
  }, [onRuleHover])

  return (
    <div className="flex flex-col h-full bg-white rounded-lg border border-gray-200">
      {/* Header */}
      <div className="flex items-center gap-2 px-4 py-3 border-b border-gray-200">
        <Settings2 className="h-5 w-5 text-gray-600" />
        <h2 className="text-sm font-semibold text-gray-900">Parser Configuration</h2>
      </div>

      {/* Tab Switcher */}
      <div className="flex border-b border-gray-200">
        <button
          onClick={() => setActiveTab('custom-rules')}
          className={`flex-1 flex items-center justify-center gap-2 px-4 py-3 text-sm font-medium transition-colors ${
            activeTab === 'custom-rules'
              ? 'text-purple-700 border-b-2 border-purple-600 bg-purple-50'
              : 'text-gray-600 hover:text-gray-900 hover:bg-gray-50'
          }`}
        >
          <FileCode2 className="h-4 w-4" />
          <span>Custom Rules</span>
          {customRulesCount > 0 && (
            <span className={`text-xs px-1.5 py-0.5 rounded-full ${
              activeTab === 'custom-rules'
                ? 'bg-purple-200 text-purple-800'
                : 'bg-gray-200 text-gray-700'
            }`}>
              {customRulesCount}
            </span>
          )}
        </button>
        <button
          onClick={() => setActiveTab('dynamic-nodes')}
          className={`flex-1 flex items-center justify-center gap-2 px-4 py-3 text-sm font-medium transition-colors ${
            activeTab === 'dynamic-nodes'
              ? 'text-orange-700 border-b-2 border-orange-600 bg-orange-50'
              : 'text-gray-600 hover:text-gray-900 hover:bg-gray-50'
          }`}
        >
          <Layers className="h-4 w-4" />
          <span>Dynamic Nodes</span>
          {dynamicNodesCount > 0 && (
            <span className={`text-xs px-1.5 py-0.5 rounded-full ${
              activeTab === 'dynamic-nodes'
                ? 'bg-orange-200 text-orange-800'
                : 'bg-gray-200 text-gray-700'
            }`}>
              {dynamicNodesCount}
            </span>
          )}
        </button>
      </div>

      {/* Tab Content */}
      <div className="flex-1 overflow-hidden">
        {activeTab === 'custom-rules' ? (
          <CustomRulesTab
            projectId={projectId}
            onRuleHover={handleCustomRuleHover}
            onRulesChange={onRulesChange}
          />
        ) : (
          <DynamicNodesTab
            projectId={projectId}
            onRuleHover={handleDynamicNodeHover}
            onRulesChange={onRulesChange}
          />
        )}
      </div>
    </div>
  )
}
