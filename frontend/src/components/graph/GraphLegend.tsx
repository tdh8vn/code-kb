import { EDGE_TYPE_COLORS, getNodeColor } from '@/types/graph'

interface GraphLegendProps {
  showEdgeTypes?: boolean
  /** Node types to display in the legend */
  nodeTypes?: string[]
}

// Default node types (fallback if not provided) - includes common definition types
const DEFAULT_NODE_TYPES = [
  // Structural nodes
  'File',
  'Module',
  'Package',
  // Class-like types
  'Class',
  'Interface',
  'Enum',
  'Struct',
  'Trait',
  // Function-like types
  'Function',
  'Method',
  'Constructor',
  // Other common types
  'Field',
  'Property',
]

const DISPLAY_EDGE_TYPES = [
  'CALLS',
  'DEFINES',
  'INHERITS',
  'IMPLEMENTS',
  'IMPORTS',
  'FILE_DIRECT_MATCH',
  'FILE_PARTIAL_MATCH',
  'FILE_REFERENCES',
  'FILE_UTILITY',
]

export function GraphLegend({ showEdgeTypes = false, nodeTypes }: GraphLegendProps) {
  const displayNodeTypes = nodeTypes || DEFAULT_NODE_TYPES

  return (
    <div className="bg-white/90 backdrop-blur-sm rounded-lg shadow-sm border border-gray-200 p-3 text-xs">
      <div className="mb-2">
        <span className="font-medium text-gray-700">Node Types</span>
      </div>
      <div className="grid grid-cols-2 gap-x-4 gap-y-1">
        {displayNodeTypes.map((nodeType) => (
          <div key={nodeType} className="flex items-center gap-1.5">
            <span
              className="w-2.5 h-2.5 rounded-full flex-shrink-0"
              style={{ backgroundColor: getNodeColor(nodeType) }}
            />
            <span className="text-gray-600 truncate">{nodeType}</span>
          </div>
        ))}
      </div>

      {showEdgeTypes && (
        <>
          <div className="mt-3 pt-2 border-t border-gray-200 mb-2">
            <span className="font-medium text-gray-700">Relationships</span>
          </div>
          <div className="grid grid-cols-2 gap-x-4 gap-y-1">
            {DISPLAY_EDGE_TYPES.map((edgeType) => (
              <div key={edgeType} className="flex items-center gap-1.5">
                <span
                  className="w-4 h-0.5 flex-shrink-0"
                  style={{ backgroundColor: EDGE_TYPE_COLORS[edgeType] || '#94a3b8' }}
                />
                <span className="text-gray-600 truncate">{edgeType}</span>
              </div>
            ))}
          </div>
        </>
      )}
    </div>
  )
}
