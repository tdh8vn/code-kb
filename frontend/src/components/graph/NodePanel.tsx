import { X, FileCode, GitBranch, ArrowRight, ArrowLeft, ExternalLink } from 'lucide-react'
import { Button } from '@/components/ui'
import type { ForceGraphNode, GraphEdge } from '@/types/graph'

interface NodePanelProps {
  node: ForceGraphNode | null
  edges: GraphEdge[]
  onClose: () => void
  onNavigateToNode?: (qualifiedName: string) => void
  onViewCallGraph?: (qualifiedName: string) => void
}

export function NodePanel({
  node,
  edges,
  onClose,
  onNavigateToNode,
  onViewCallGraph,
}: NodePanelProps) {
  if (!node) return null

  // Separate incoming and outgoing relationships
  const outgoingEdges = edges.filter((e) => e.source === node.qualifiedName)
  const incomingEdges = edges.filter((e) => e.target === node.qualifiedName)

  const nodeTypeColor = getNodeTypeColor(node.nodeType)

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
              {node.nodeType}
            </span>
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

      {/* Content */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4">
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

        {/* Actions */}
        {(node.nodeType === 'Function' ||
          node.nodeType === 'Method' ||
          node.nodeType === 'Constructor') && (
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
      </div>
    </div>
  )
}

// Helper function to get node type color
function getNodeTypeColor(nodeType: string): string {
  const colors: Record<string, string> = {
    Project: '#6366f1',
    Package: '#8b5cf6',
    Folder: '#a855f7',
    File: '#d946ef',
    Module: '#ec4899',
    Class: '#f43f5e',
    Interface: '#ef4444',
    Enum: '#f97316',
    Type: '#fb923c',
    Function: '#22c55e',
    Method: '#10b981',
    Constructor: '#14b8a6',
    ExternalPackage: '#64748b',
  }
  return colors[nodeType] || '#64748b'
}

// Helper function to get short name from qualified name
function getShortName(qualifiedName: string): string {
  const parts = qualifiedName.split('.')
  return parts[parts.length - 1] || qualifiedName
}
