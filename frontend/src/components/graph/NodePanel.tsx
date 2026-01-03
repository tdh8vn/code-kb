import { useState } from 'react'
import { X, FileCode, GitBranch, ArrowRight, ArrowLeft, ExternalLink, Sparkles, Info } from 'lucide-react'
import { Button } from '@/components/ui'
import type { ForceGraphNode, GraphEdge } from '@/types/graph'
import { getNodeColor, getForceNodeDisplayType, isCallable } from '@/types/graph'

interface NodePanelProps {
  node: ForceGraphNode | null
  edges: GraphEdge[]
  onClose: () => void
  onNavigateToNode?: (qualifiedName: string) => void
  onViewCallGraph?: (qualifiedName: string) => void
}

type TabType = 'info' | 'ai-description'

export function NodePanel({
  node,
  edges,
  onClose,
  onNavigateToNode,
  onViewCallGraph,
}: NodePanelProps) {
  const [activeTab, setActiveTab] = useState<TabType>('info')

  if (!node) return null

  // Separate incoming and outgoing relationships
  const outgoingEdges = edges.filter((e) => e.source === node.qualifiedName)
  const incomingEdges = edges.filter((e) => e.target === node.qualifiedName)

  // Use definition type with fallback to node type for display
  const displayType = getForceNodeDisplayType(node)
  const nodeTypeColor = getNodeColor(displayType)

  // Check if node has AI description
  const hasDescription = !!node.description

  return (
    <div className="w-80 bg-white border-l border-gray-200 flex flex-col h-full">
      {/* Header */}
      <div className="p-4 border-b border-gray-200 flex items-start justify-between">
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 mb-1">
            <span
              className="px-2 py-0.5 text-xs font-medium rounded-full text-white"
              style={{ backgroundColor: nodeTypeColor }}
            >
              {displayType}
            </span>
            {node.nodeClassifications && node.nodeClassifications.length > 0 && (
              <span className="px-2 py-0.5 text-xs font-medium rounded-full bg-purple-100 text-purple-700">
                {node.nodeClassifications[0]}
              </span>
            )}
          </div>
          <h3 className="text-lg font-semibold text-gray-900 truncate" title={node.name}>
            {node.name}
          </h3>
          <p className="text-sm text-gray-500 truncate" title={node.qualifiedName}>
            {node.qualifiedName}
          </p>
        </div>
        <button
          onClick={onClose}
          className="p-1 hover:bg-gray-100 rounded-md text-gray-500"
        >
          <X className="h-5 w-5" />
        </button>
      </div>

      {/* Tabs */}
      <div className="flex border-b border-gray-200">
        <button
          onClick={() => setActiveTab('info')}
          className={`flex-1 px-4 py-2 text-sm font-medium flex items-center justify-center gap-1.5 border-b-2 transition-colors ${
            activeTab === 'info'
              ? 'border-blue-500 text-blue-600'
              : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
          }`}
        >
          <Info className="h-4 w-4" />
          Info
        </button>
        <button
          onClick={() => setActiveTab('ai-description')}
          className={`flex-1 px-4 py-2 text-sm font-medium flex items-center justify-center gap-1.5 border-b-2 transition-colors ${
            activeTab === 'ai-description'
              ? 'border-purple-500 text-purple-600'
              : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
          }`}
        >
          <Sparkles className="h-4 w-4" />
          AI Description
          {hasDescription && (
            <span className="ml-1 w-2 h-2 rounded-full bg-green-500" title="Description available" />
          )}
        </button>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4">
        {activeTab === 'info' && (
          <>
            {/* Location */}
            {node.filePath && (
              <div>
                <h4 className="text-sm font-medium text-gray-700 mb-2 flex items-center gap-1">
                  <FileCode className="h-4 w-4" />
                  Location
                </h4>
                <div className="bg-gray-50 rounded-lg p-3 text-sm">
                  <p className="text-gray-600 break-all">{node.filePath}</p>
                  {node.startLine && (
                    <p className="text-gray-500 mt-1">
                      Line {node.startLine}
                      {node.endLine && node.endLine !== node.startLine && ` - ${node.endLine}`}
                    </p>
                  )}
                </div>
              </div>
            )}

            {/* Actions - Show call graph for callable types */}
            {isCallable(displayType) && (
              <div>
                <h4 className="text-sm font-medium text-gray-700 mb-2 flex items-center gap-1">
                  <GitBranch className="h-4 w-4" />
                  Actions
                </h4>
                <Button
                  variant="outline"
                  size="sm"
                  className="w-full"
                  onClick={() => onViewCallGraph?.(node.qualifiedName)}
                >
                  <ExternalLink className="h-4 w-4 mr-2" />
                  View Call Graph
                </Button>
              </div>
            )}

            {/* Outgoing Relationships */}
            {outgoingEdges.length > 0 && (
              <div>
                <h4 className="text-sm font-medium text-gray-700 mb-2 flex items-center gap-1">
                  <ArrowRight className="h-4 w-4" />
                  Outgoing ({outgoingEdges.length})
                </h4>
                <div className="space-y-1 max-h-40 overflow-y-auto">
                  {outgoingEdges.map((edge) => (
                    <button
                      key={edge.id}
                      onClick={() => onNavigateToNode?.(edge.target)}
                      className="w-full text-left px-2 py-1.5 rounded-md hover:bg-gray-100 text-sm group"
                    >
                      <span className="text-xs text-gray-400 uppercase">{edge.edge_type}</span>
                      <span className="block text-gray-700 truncate group-hover:text-blue-600">
                        {getShortName(edge.target)}
                      </span>
                    </button>
                  ))}
                </div>
              </div>
            )}

            {/* Incoming Relationships */}
            {incomingEdges.length > 0 && (
              <div>
                <h4 className="text-sm font-medium text-gray-700 mb-2 flex items-center gap-1">
                  <ArrowLeft className="h-4 w-4" />
                  Incoming ({incomingEdges.length})
                </h4>
                <div className="space-y-1 max-h-40 overflow-y-auto">
                  {incomingEdges.map((edge) => (
                    <button
                      key={edge.id}
                      onClick={() => onNavigateToNode?.(edge.source)}
                      className="w-full text-left px-2 py-1.5 rounded-md hover:bg-gray-100 text-sm group"
                    >
                      <span className="text-xs text-gray-400 uppercase">{edge.edge_type}</span>
                      <span className="block text-gray-700 truncate group-hover:text-blue-600">
                        {getShortName(edge.source)}
                      </span>
                    </button>
                  ))}
                </div>
              </div>
            )}

            {outgoingEdges.length === 0 && incomingEdges.length === 0 && (
              <div className="text-center py-4 text-gray-500 text-sm">
                No relationships found
              </div>
            )}
          </>
        )}

        {activeTab === 'ai-description' && (
          <div className="space-y-4">
            {hasDescription ? (
              <>
                {/* AI Description */}
                <div>
                  <h4 className="text-sm font-medium text-gray-700 mb-2 flex items-center gap-1">
                    <Sparkles className="h-4 w-4 text-purple-500" />
                    AI-Generated Description
                  </h4>
                  <div className="bg-gradient-to-br from-purple-50 to-blue-50 rounded-lg p-4 text-sm">
                    <p className="text-gray-700 whitespace-pre-wrap leading-relaxed">
                      {node.description}
                    </p>
                  </div>
                </div>

                {/* Enrichment Data Preview */}
                {node.customEnrichmentData && Object.keys(node.customEnrichmentData).length > 0 && (
                  <div>
                    <h4 className="text-sm font-medium text-gray-700 mb-2">
                      Enriched Metadata
                    </h4>
                    <div className="bg-gray-50 rounded-lg p-3 text-sm space-y-2">
                      {Object.entries(node.customEnrichmentData).slice(0, 5).map(([key, value]) => (
                        <div key={key}>
                          <span className="text-gray-500 text-xs uppercase">
                            {key.replace(/_/g, ' ')}
                          </span>
                          <p className="text-gray-700 truncate">
                            {typeof value === 'string'
                              ? value
                              : Array.isArray(value)
                                ? value.join(', ')
                                : JSON.stringify(value)}
                          </p>
                        </div>
                      ))}
                      {Object.keys(node.customEnrichmentData).length > 5 && (
                        <p className="text-gray-400 text-xs">
                          +{Object.keys(node.customEnrichmentData).length - 5} more fields
                        </p>
                      )}
                    </div>
                  </div>
                )}
              </>
            ) : (
              <div className="text-center py-8">
                <Sparkles className="h-12 w-12 text-gray-300 mx-auto mb-3" />
                <p className="text-gray-500 text-sm">
                  No AI description available
                </p>
                <p className="text-gray-400 text-xs mt-1">
                  Run enrichment to generate descriptions
                </p>
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  )
}

// Helper function to get short name from qualified name
function getShortName(qualifiedName: string): string {
  const parts = qualifiedName.split('.')
  return parts[parts.length - 1] || qualifiedName
}
