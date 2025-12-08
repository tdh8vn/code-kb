import { useRef, useEffect } from 'react'
import { Orb, OrbEventType } from '@memgraph/orb'
import type { ForceGraphData, ForceGraphNode, ForceGraphLink } from '@/types/graph'
import { NODE_TYPE_COLORS, EDGE_TYPE_COLORS } from '@/types/graph'

interface GraphViewerProps {
  data: ForceGraphData
  onNodeClick?: (node: ForceGraphNode) => void
  onNodeHover?: (node: ForceGraphNode | null) => void
  selectedNodeId?: string | null
}

// Helper function to determine node size based on type
function getNodeSize(nodeType: string): number {
  switch (nodeType) {
    case 'Project':
      return 40
    case 'Package':
      return 30
    case 'Folder':
      return 25
    case 'File':
      return 20
    case 'Module':
      return 20
    case 'Class':
      return 18
    case 'Interface':
      return 18
    case 'Enum':
      return 15
    case 'Function':
      return 12
    case 'Method':
      return 10
    case 'Constructor':
      return 10
    default:
      return 12
  }
}

// Convert ForceGraphData to Orb format with proper ID handling
function toOrbData(data: ForceGraphData) {
  // Create a set of valid node IDs for validation
  const nodeIdSet = new Set(data.nodes.map(n => n.id))

  // Convert nodes
  const nodes = data.nodes.map((node) => ({
    id: node.id,
    label: node.name,
    data: { ...node },
  }))

  // Convert edges - handle both string IDs and object references
  const edges = data.links
    .filter(link => {
      // Get source and target IDs, handling both string and object forms
      const sourceId = typeof link.source === 'string'
        ? link.source
        : (link.source as unknown as ForceGraphNode)?.id
      const targetId = typeof link.target === 'string'
        ? link.target
        : (link.target as unknown as ForceGraphNode)?.id

      // Only include edges where both source and target exist in nodes
      return sourceId && targetId && nodeIdSet.has(sourceId) && nodeIdSet.has(targetId)
    })
    .map((link, index) => {
      const sourceId = typeof link.source === 'string'
        ? link.source
        : (link.source as unknown as ForceGraphNode)?.id
      const targetId = typeof link.target === 'string'
        ? link.target
        : (link.target as unknown as ForceGraphNode)?.id

      return {
        id: `edge-${index}`,
        start: sourceId,
        end: targetId,
        label: link.edgeType,
        data: { ...link },
      }
    })

  return { nodes, edges }
}

export function GraphViewer({
  data,
  onNodeClick,
  onNodeHover,
  selectedNodeId,
}: GraphViewerProps) {
  const containerRef = useRef<HTMLDivElement>(null)
  const orbRef = useRef<Orb | null>(null)
  const selectedIdRef = useRef<string | null>(selectedNodeId || null)
  const dataRef = useRef<ForceGraphData>(data)

  // Keep refs in sync
  useEffect(() => {
    selectedIdRef.current = selectedNodeId || null
  }, [selectedNodeId])

  useEffect(() => {
    dataRef.current = data
  }, [data])

  // Initialize Orb once
  useEffect(() => {
    if (!containerRef.current) return

    // Clean up any existing canvas
    while (containerRef.current.firstChild) {
      containerRef.current.removeChild(containerRef.current.firstChild)
    }

    try {
      // Create Orb instance
      const orb = new Orb(containerRef.current)

      // Set up default styles based on node/edge types
      orb.data.setDefaultStyle({
        getNodeStyle(node) {
          const nodeData = node.data as ForceGraphNode
          const nodeType = nodeData?.nodeType || 'Unknown'
          const isSelected = selectedIdRef.current === node.id
          const baseColor = NODE_TYPE_COLORS[nodeType] || '#64748b'

          return {
            size: getNodeSize(nodeType),
            color: baseColor,
            borderWidth: isSelected ? 4 : 1,
            borderColor: isSelected ? '#2563eb' : baseColor,
            fontSize: 11,
            fontColor: '#374151',
            label: nodeData?.name || '',
          }
        },
        getEdgeStyle(edge) {
          const edgeData = edge.data as ForceGraphLink
          const edgeType = edgeData?.edgeType || 'CALLS'
          return {
            color: EDGE_TYPE_COLORS[edgeType] || '#94a3b8',
            width: 1.5,
            fontSize: 9,
            fontColor: '#6b7280',
            label: '',
          }
        },
      })

      // Event handlers
      orb.events.on(OrbEventType.NODE_CLICK, (event) => {
        if (event.node && onNodeClick) {
          const nodeData = event.node.data as ForceGraphNode
          if (nodeData) {
            onNodeClick(nodeData)
          }
        }
      })

      orb.events.on(OrbEventType.NODE_HOVER, (event) => {
        if (onNodeHover) {
          if (event.node) {
            const nodeData = event.node.data as ForceGraphNode
            onNodeHover(nodeData || null)
          } else {
            onNodeHover(null)
          }
        }
      })

      orbRef.current = orb

      // Load initial data if available
      if (dataRef.current.nodes.length > 0) {
        const orbData = toOrbData(dataRef.current)
        orb.data.setup(orbData)
        orb.view.render(() => {
          setTimeout(() => {
            orb.view.recenter()
          }, 100)
        })
      }
    } catch (error) {
      console.error('Failed to initialize Orb:', error)
    }

    return () => {
      orbRef.current = null
    }
  }, [onNodeClick, onNodeHover])

  // Update data when it changes
  useEffect(() => {
    if (!orbRef.current) return
    if (!data.nodes.length) return

    const orbData = toOrbData(data)

    try {
      orbRef.current.data.setup(orbData)
      orbRef.current.view.render(() => {
        setTimeout(() => {
          orbRef.current?.view.recenter()
        }, 100)
      })
    } catch (error) {
      console.error('Error updating Orb data:', error)
    }
  }, [data])

  // Update styles when selection changes
  useEffect(() => {
    if (!orbRef.current) return

    try {
      orbRef.current.view.render()
    } catch (error) {
      console.error('Error updating Orb selection:', error)
    }
  }, [selectedNodeId])

  // Empty state
  if (!data.nodes.length) {
    return (
      <div className="w-full h-full bg-gray-50 dark:bg-gray-900 rounded-lg flex items-center justify-center" style={{ minHeight: '400px' }}>
        <div className="text-center text-gray-500 dark:text-gray-400">
          <svg className="w-16 h-16 mx-auto mb-4 text-gray-300" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1} d="M13 10V3L4 14h7v7l9-11h-7z" />
          </svg>
          <p className="text-lg font-medium">No graph data</p>
          <p className="text-sm">Index your project to see the code graph</p>
        </div>
      </div>
    )
  }

  return (
    <div
      ref={containerRef}
      className="w-full h-full bg-gray-50 dark:bg-gray-900 rounded-lg overflow-hidden"
      style={{ minHeight: '400px' }}
    />
  )
}
