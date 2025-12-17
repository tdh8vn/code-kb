import { useRef, useEffect, useCallback, useState } from 'react'
import ForceGraph2D from 'react-force-graph-2d'
import type { ForceGraphData, ForceGraphNode, ForceGraphLink } from '@/types/graph'
import { NODE_TYPE_COLORS, EDGE_TYPE_COLORS } from '@/types/graph'

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type GraphRef = any

interface GraphViewerProps {
  data: ForceGraphData
  onNodeClick?: (node: ForceGraphNode) => void
  onNodeHover?: (node: ForceGraphNode | null) => void
  selectedNodeId?: string | null
  onGraphReady?: (ref: GraphRef) => void
}

// Helper function to determine node size based on type
function getNodeSize(nodeType: string): number {
  switch (nodeType) {
    case 'Project':
      return 20
    case 'Package':
      return 15
    case 'Folder':
      return 12
    case 'File':
      return 10
    case 'Module':
      return 10
    case 'Class':
      return 8
    case 'Interface':
      return 8
    case 'Enum':
      return 6
    case 'Function':
      return 5
    case 'Method':
      return 4
    case 'Constructor':
      return 4
    case 'DynamicNode':
      return 6
    default:
      return 5
  }
}

export function GraphViewer({
  data,
  onNodeClick,
  onNodeHover,
  selectedNodeId,
  onGraphReady,
}: GraphViewerProps) {
  const containerRef = useRef<HTMLDivElement>(null)
  const graphRef = useRef<GraphRef>(null)
  const [dimensions, setDimensions] = useState({ width: 800, height: 600 })

  // Update dimensions on container resize
  useEffect(() => {
    if (!containerRef.current) return

    const resizeObserver = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const { width, height } = entry.contentRect
        if (width > 0 && height > 0) {
          setDimensions({ width, height })
        }
      }
    })

    resizeObserver.observe(containerRef.current)

    // Initial size
    const rect = containerRef.current.getBoundingClientRect()
    if (rect.width > 0 && rect.height > 0) {
      setDimensions({ width: rect.width, height: rect.height })
    }

    return () => resizeObserver.disconnect()
  }, [])

  // Expose graph methods to parent
  useEffect(() => {
    if (graphRef.current && onGraphReady) {
      onGraphReady(graphRef.current)
    }
  }, [onGraphReady])

  // Center on selected node when it changes
  useEffect(() => {
    if (selectedNodeId && graphRef.current) {
      const node = data.nodes.find(n => n.id === selectedNodeId)
      if (node && 'x' in node && 'y' in node) {
        graphRef.current.centerAt(node.x as number, node.y as number, 500)
      }
    }
  }, [selectedNodeId, data.nodes])

  // Node click handler
  const handleNodeClick = useCallback((node: ForceGraphNode) => {
    if (onNodeClick) {
      onNodeClick(node)
    }
  }, [onNodeClick])

  // Node hover handler
  const handleNodeHover = useCallback((node: ForceGraphNode | null) => {
    if (onNodeHover) {
      onNodeHover(node)
    }
  }, [onNodeHover])

  // Custom node canvas rendering
  const nodeCanvasObject = useCallback((node: ForceGraphNode, ctx: CanvasRenderingContext2D, globalScale: number) => {
    const isSelected = node.id === selectedNodeId
    const size = getNodeSize(node.nodeType)
    const color = NODE_TYPE_COLORS[node.nodeType] || '#64748b'

    // Draw node circle
    ctx.beginPath()
    ctx.arc(node.x as number, node.y as number, size, 0, 2 * Math.PI)
    ctx.fillStyle = color
    ctx.fill()

    // Draw selection ring
    if (isSelected) {
      ctx.strokeStyle = '#2563eb'
      ctx.lineWidth = 3 / globalScale
      ctx.stroke()
    }

    // Draw label if zoomed in enough
    if (globalScale > 0.5) {
      const label = node.name
      const fontSize = Math.max(10 / globalScale, 3)
      ctx.font = `${fontSize}px Sans-Serif`
      ctx.textAlign = 'center'
      ctx.textBaseline = 'middle'
      ctx.fillStyle = '#374151'
      ctx.fillText(label, node.x as number, (node.y as number) + size + fontSize)
    }
  }, [selectedNodeId])

  // Custom link rendering
  const linkColor = useCallback((link: ForceGraphLink) => {
    return EDGE_TYPE_COLORS[link.edgeType] || '#94a3b8'
  }, [])

  // Empty state
  if (!data.nodes.length) {
    return (
      <div
        ref={containerRef}
        className="w-full h-full bg-gray-50 dark:bg-gray-900 rounded-lg flex items-center justify-center"
        style={{ minHeight: '400px' }}
      >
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
    >
      <ForceGraph2D
        ref={graphRef}
        graphData={data}
        width={dimensions.width}
        height={dimensions.height}
        nodeId="id"
        nodeLabel={(node: ForceGraphNode) => `${node.name} (${node.nodeType})`}
        nodeCanvasObject={nodeCanvasObject}
        nodePointerAreaPaint={(node: ForceGraphNode, color, ctx) => {
          const size = getNodeSize(node.nodeType)
          ctx.beginPath()
          ctx.arc(node.x as number, node.y as number, size + 2, 0, 2 * Math.PI)
          ctx.fillStyle = color
          ctx.fill()
        }}
        linkSource="source"
        linkTarget="target"
        linkColor={linkColor}
        linkWidth={1.5}
        linkDirectionalArrowLength={4}
        linkDirectionalArrowRelPos={1}
        onNodeClick={handleNodeClick}
        onNodeHover={handleNodeHover}
        cooldownTicks={100}
        warmupTicks={50}
        d3AlphaDecay={0.02}
        d3VelocityDecay={0.3}
        enableNodeDrag={true}
        enableZoomInteraction={true}
        enablePanInteraction={true}
        backgroundColor="transparent"
      />
    </div>
  )
}
