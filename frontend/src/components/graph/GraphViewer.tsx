import { useRef, useEffect } from 'react'
import { Orb, OrbEventType } from '@memgraph/orb'
import type { ForceGraphData, ForceGraphNode } from '@/types/graph'
import { NODE_TYPE_COLORS, EDGE_TYPE_COLORS } from '@/types/graph'

interface GraphViewerProps {
  data: ForceGraphData
  onNodeClick?: (node: ForceGraphNode) => void
  onNodeHover?: (node: ForceGraphNode | null) => void
  selectedNodeId?: string | null
}

// Convert ForceGraphData to Orb format
function toOrbData(data: ForceGraphData) {
  const nodes = data.nodes.map((node) => ({
    id: node.id,
    label: node.name,
    data: {
      ...node,
    },
  }))

  const edges = data.links.map((link, index) => ({
    id: `edge-${index}`,
    start: link.source,
    end: link.target,
    label: link.edgeType,
    data: {
      ...link,
    },
  }))

  return { nodes, edges }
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

export function GraphViewer({
  data,
  onNodeClick,
  onNodeHover,
  selectedNodeId,
}: GraphViewerProps) {
  const containerRef = useRef<HTMLDivElement>(null)
  const orbRef = useRef<Orb | null>(null)
  const selectedIdRef = useRef<string | null>(selectedNodeId || null)

  // Keep selectedIdRef in sync
  useEffect(() => {
    selectedIdRef.current = selectedNodeId || null
  }, [selectedNodeId])

  // Initialize Orb
  useEffect(() => {
    if (!containerRef.current) return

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
          borderWidth: isSelected ? 3 : 1,
          borderColor: isSelected ? '#1d4ed8' : baseColor,
          fontSize: 12,
          fontColor: '#374151',
          label: node.data?.name || '',
        }
      },
      getEdgeStyle(edge) {
        const edgeType = edge.data?.edgeType || 'CALLS'
        return {
          color: EDGE_TYPE_COLORS[edgeType] || '#94a3b8',
          width: 1.5,
          fontSize: 10,
          fontColor: '#6b7280',
          label: '',
        }
      },
    })

    // Event handlers
    orb.events.on(OrbEventType.NODE_CLICK, (event) => {
      if (event.node && onNodeClick) {
        const nodeData = event.node.data as ForceGraphNode
        onNodeClick(nodeData)
      }
    })

    orb.events.on(OrbEventType.NODE_HOVER, (event) => {
      if (onNodeHover) {
        if (event.node) {
          const nodeData = event.node.data as ForceGraphNode
          onNodeHover(nodeData)
        } else {
          onNodeHover(null)
        }
      }
    })

    orbRef.current = orb

    return () => {
      // Cleanup
      orbRef.current = null
    }
  }, [onNodeClick, onNodeHover])

  // Update data when it changes
  useEffect(() => {
    if (!orbRef.current || !data.nodes.length) return

    const orbData = toOrbData(data)

    try {
      orbRef.current.data.setup(orbData)
      orbRef.current.view.render(() => {
        // Fit view after render
        orbRef.current?.view.recenter()
      })
    } catch (error) {
      console.error('Error setting up Orb data:', error)
    }
  }, [data])

  // Update styles when selection changes
  useEffect(() => {
    if (!orbRef.current) return

    // Re-render to apply new selection styles
    orbRef.current.view.render()
  }, [selectedNodeId])

  return (
    <div
      ref={containerRef}
      className="w-full h-full bg-gray-50 rounded-lg overflow-hidden"
      style={{ minHeight: '400px' }}
    />
  )
}
