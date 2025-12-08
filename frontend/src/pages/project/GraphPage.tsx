import { useState, useCallback, useEffect } from 'react'
import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { GraphViewer, NodePanel, GraphControls, GraphLegend } from '@/components/graph'
import { Button, Skeleton } from '@/components/ui'
import { graphApi } from '@/services/api/graph'
import { toForceGraphData } from '@/types/graph'
import type {
  GraphData,
  GraphStats,
  ForceGraphData,
  ForceGraphNode,
  GraphEdge,
} from '@/types/graph'
import { useQuery } from '@tanstack/react-query'
import { ArrowLeft, AlertCircle, BarChart3, RefreshCw, ExternalLink } from 'lucide-react'

const ALL_NODE_TYPES = [
  'Function',
  'Class',
  'Method',
  'Module',
  'File',
  'Package',
  'Interface',
  'Enum',
  'Constructor',
]

export function GraphPage() {
  const { id: projectId } = useParams<{ id: string }>()

  // State
  const [selectedNode, setSelectedNode] = useState<ForceGraphNode | null>(null)
  const [nodeEdges, setNodeEdges] = useState<GraphEdge[]>([])
  const [searchQuery, setSearchQuery] = useState('')
  const [selectedNodeTypes, setSelectedNodeTypes] = useState<string[]>(ALL_NODE_TYPES)
  const [graphData, setGraphData] = useState<ForceGraphData>({ nodes: [], links: [] })

  // Fetch graph stats
  const {
    data: stats,
    isLoading: statsLoading,
    error: statsError,
  } = useQuery<GraphStats>({
    queryKey: ['graph-stats', projectId],
    queryFn: () => graphApi.getStats(projectId!),
    enabled: !!projectId,
  })

  // Fetch initial nodes
  const {
    data: nodesData,
    isLoading: nodesLoading,
    error: nodesError,
    refetch: refetchNodes,
  } = useQuery<GraphData>({
    queryKey: ['graph-nodes', projectId, searchQuery],
    queryFn: () =>
      graphApi.getNodes(projectId!, {
        limit: 500,
        search: searchQuery || undefined,
      }),
    enabled: !!projectId,
  })

  // Fetch edges
  const { data: edgesData } = useQuery<GraphData>({
    queryKey: ['graph-edges', projectId],
    queryFn: () =>
      graphApi.getEdges(projectId!, {
        limit: 1000,
      }),
    enabled: !!projectId,
  })

  // Combine and filter data
  useEffect(() => {
    if (!nodesData) return

    const allNodes = nodesData.nodes.filter((node) =>
      selectedNodeTypes.includes(node.node_type)
    )

    const allEdges = edgesData?.edges || []

    // Filter edges to only include visible nodes
    const nodeIds = new Set(allNodes.map((n) => n.qualified_name))
    const filteredEdges = allEdges.filter(
      (e) => nodeIds.has(e.source) && nodeIds.has(e.target)
    )

    const forceData = toForceGraphData({
      nodes: allNodes,
      edges: filteredEdges,
    })

    setGraphData(forceData)
  }, [nodesData, edgesData, selectedNodeTypes])

  // Handle node click
  const handleNodeClick = useCallback(
    async (node: ForceGraphNode) => {
      setSelectedNode(node)

      // Fetch node details with relationships
      try {
        const data = await graphApi.getNode(projectId!, node.qualifiedName)
        setNodeEdges(data.edges)
      } catch (error) {
        console.error('Failed to fetch node details:', error)
        setNodeEdges([])
      }
    },
    [projectId]
  )

  // Handle navigate to node
  const handleNavigateToNode = useCallback(
    async (qualifiedName: string) => {
      const node = graphData.nodes.find((n) => n.qualifiedName === qualifiedName)
      if (node) {
        setSelectedNode(node)
        try {
          const data = await graphApi.getNode(projectId!, qualifiedName)
          setNodeEdges(data.edges)
        } catch (error) {
          console.error('Failed to fetch node details:', error)
        }
      }
    },
    [graphData.nodes, projectId]
  )

  // Handle view call graph
  const handleViewCallGraph = useCallback(
    async (qualifiedName: string) => {
      try {
        const data = await graphApi.getCallGraph(projectId!, qualifiedName, {
          depth: 3,
          direction: 'both',
        })
        const forceData = toForceGraphData(data)
        setGraphData(forceData)
      } catch (error) {
        console.error('Failed to fetch call graph:', error)
      }
    },
    [projectId]
  )

  // Graph controls
  const handleSearch = useCallback((query: string) => {
    setSearchQuery(query)
  }, [])

  const handleFilterChange = useCallback((nodeTypes: string[]) => {
    setSelectedNodeTypes(nodeTypes)
  }, [])

  const handleZoomIn = useCallback(() => {
    // Note: need to implement via ForceGraph2D ref
  }, [])

  const handleZoomOut = useCallback(() => {
    // Note: need to implement via ForceGraph2D ref
  }, [])

  const handleFitView = useCallback(() => {
    // Note: need to implement via ForceGraph2D ref
  }, [])

  const handleReset = useCallback(() => {
    setSelectedNode(null)
    setNodeEdges([])
    setSearchQuery('')
    setSelectedNodeTypes(ALL_NODE_TYPES)
    refetchNodes()
  }, [refetchNodes])

  // Loading state
  if (nodesLoading || statsLoading) {
    return (
      <Layout>
        <div className="h-[calc(100vh-64px)] flex flex-col">
          <div className="p-4 border-b border-gray-200">
            <Skeleton className="h-10 w-full" />
          </div>
          <div className="flex-1 flex items-center justify-center">
            <div className="text-center">
              <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600 mx-auto mb-4" />
              <p className="text-gray-600">Loading graph data...</p>
            </div>
          </div>
        </div>
      </Layout>
    )
  }

  // Error state
  if (nodesError || statsError) {
    return (
      <Layout>
        <div className="h-[calc(100vh-64px)] flex items-center justify-center">
          <div className="text-center">
            <AlertCircle className="h-12 w-12 text-red-500 mx-auto mb-4" />
            <h3 className="text-lg font-medium text-gray-900 mb-2">
              Failed to load graph
            </h3>
            <p className="text-gray-600 mb-4">
              {nodesError instanceof Error
                ? nodesError.message
                : 'An error occurred while loading the graph'}
            </p>
            <div className="flex gap-2 justify-center">
              <Link to={`/projects/${projectId}`}>
                <Button variant="outline">
                  <ArrowLeft className="h-4 w-4 mr-2" />
                  Back to Project
                </Button>
              </Link>
              <Button onClick={() => refetchNodes()}>
                <RefreshCw className="h-4 w-4 mr-2" />
                Retry
              </Button>
            </div>
          </div>
        </div>
      </Layout>
    )
  }

  // Empty state
  if (graphData.nodes.length === 0) {
    return (
      <Layout>
        <div className="h-[calc(100vh-64px)] flex items-center justify-center">
          <div className="text-center">
            <BarChart3 className="h-12 w-12 text-gray-400 mx-auto mb-4" />
            <h3 className="text-lg font-medium text-gray-900 mb-2">
              No graph data available
            </h3>
            <p className="text-gray-600 mb-4">
              The project has not been indexed yet, or no nodes match your filters.
            </p>
            <Link to={`/projects/${projectId}`}>
              <Button variant="outline">
                <ArrowLeft className="h-4 w-4 mr-2" />
                Back to Project
              </Button>
            </Link>
          </div>
        </div>
      </Layout>
    )
  }

  return (
    <Layout>
      <div className="h-[calc(100vh-64px)] flex flex-col">
        {/* Header with stats */}
        <div className="bg-white border-b border-gray-200 px-4 py-2 flex items-center justify-between">
          <div className="flex items-center gap-4">
            <Link
              to={`/projects/${projectId}`}
              className="text-gray-500 hover:text-gray-700"
            >
              <ArrowLeft className="h-5 w-5" />
            </Link>
            <h1 className="text-lg font-semibold text-gray-900">Code Graph</h1>
          </div>
          <div className="flex items-center gap-4">
            {stats && (
              <div className="flex items-center gap-6 text-sm text-gray-600">
                <span>
                  <strong className="text-gray-900">{stats.total_nodes}</strong> nodes
                </span>
                <span>
                  <strong className="text-gray-900">{stats.total_edges}</strong>{' '}
                  relationships
                </span>
                <span className="text-gray-400">
                  Showing {graphData.nodes.length} / {stats.total_nodes}
                </span>
              </div>
            )}
            <Link to={`/projects/${projectId}/graph-browser`}>
              <Button variant="outline" size="sm">
                <ExternalLink className="h-4 w-4 mr-1" />
                FalkorDB Browser
              </Button>
            </Link>
          </div>
        </div>

        {/* Controls */}
        <GraphControls
          onSearch={handleSearch}
          onFilterChange={handleFilterChange}
          onZoomIn={handleZoomIn}
          onZoomOut={handleZoomOut}
          onFitView={handleFitView}
          onReset={handleReset}
          selectedNodeTypes={selectedNodeTypes}
        />

        {/* Main content */}
        <div className="flex-1 flex overflow-hidden">
          {/* Graph area */}
          <div className="flex-1 relative">
            <GraphViewer
              data={graphData}
              onNodeClick={handleNodeClick}
              selectedNodeId={selectedNode?.id}
            />

            {/* Legend overlay */}
            <div className="absolute bottom-4 left-4">
              <GraphLegend />
            </div>
          </div>

          {/* Node detail panel */}
          {selectedNode && (
            <NodePanel
              node={selectedNode}
              edges={nodeEdges}
              onClose={() => {
                setSelectedNode(null)
                setNodeEdges([])
              }}
              onNavigateToNode={handleNavigateToNode}
              onViewCallGraph={handleViewCallGraph}
            />
          )}
        </div>
      </div>
    </Layout>
  )
}
