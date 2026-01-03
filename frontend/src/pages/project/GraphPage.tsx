import { useState, useCallback, useEffect, useRef, useMemo } from 'react'
import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { GraphViewer, NodePanel, GraphControls, GraphLegend } from '@/components/graph'
import { Button, Skeleton } from '@/components/ui'
import { graphApi } from '@/services/api/graph'
import { dynamicNodeTypesApi } from '@/services/api/dynamic-node-types'
import { toForceGraphData, getDisplayType } from '@/types/graph'
import type {
  GraphData,
  GraphStats,
  ForceGraphData,
  ForceGraphNode,
  GraphEdge,
} from '@/types/graph'
import { useQuery } from '@tanstack/react-query'
import { ArrowLeft, AlertCircle, BarChart3, RefreshCw, ExternalLink } from 'lucide-react'

// System node types (always available) - includes common definition types
const SYSTEM_NODE_TYPES = [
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
  'Type',
  // Function-like types
  'Function',
  'Method',
  'AsyncFunction',
  'AsyncMethod',
  'Constructor',
  'Lambda',
  // Member types
  'Field',
  'Property',
]

export function GraphPage() {
  const { id: projectId } = useParams<{ id: string }>()

  // State
  const [selectedNode, setSelectedNode] = useState<ForceGraphNode | null>(null)
  const [nodeEdges, setNodeEdges] = useState<GraphEdge[]>([])
  const [searchQuery, setSearchQuery] = useState('')
  const [graphData, setGraphData] = useState<ForceGraphData>({ nodes: [], links: [] })

  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const graphRefMethods = useRef<any>(null)

  // Fetch dynamic node types
  const { data: dynamicTypes = [] } = useQuery({
    queryKey: ['dynamic-node-types', projectId],
    queryFn: () => dynamicNodeTypesApi.list(projectId!, { is_active: true }),
    enabled: !!projectId,
  })

  // Fetch graph stats (needed for graphDefinitionTypes)
  const {
    data: stats,
    isLoading: statsLoading,
    error: statsError,
  } = useQuery<GraphStats>({
    queryKey: ['graph-stats', projectId],
    queryFn: () => graphApi.getStats(projectId!),
    enabled: !!projectId,
  })

  // P9-041: Combined node types: system + dynamic + graph-based
  // Extract definition_types from graph stats (actual values in graph)
  const graphDefinitionTypes = useMemo(() => {
    if (!stats) return []
    return stats.nodes_by_type
      .map(n => n.definition_type ?? n.node_type)
      .filter((t): t is string => Boolean(t))
  }, [stats])

  const allNodeTypes = useMemo(() => {
    const combined = new Set(SYSTEM_NODE_TYPES)
    // Add dynamic node types from dynamic_node_types table
    dynamicTypes.forEach(dt => {
      if (dt.target_node_type) {
        combined.add(dt.target_node_type)
      }
    })
    // Add actual definition_types from graph stats
    graphDefinitionTypes.forEach(gt => {
      combined.add(gt)
    })
    return [...combined].sort()
  }, [dynamicTypes, graphDefinitionTypes])

  // Selected node types (default to all)
  const [selectedNodeTypes, setSelectedNodeTypes] = useState<string[]>(SYSTEM_NODE_TYPES)

  // Update selected types when allNodeTypes changes
  useEffect(() => {
    setSelectedNodeTypes(allNodeTypes)
  }, [allNodeTypes])

  // Fetch FULL graph data (all nodes and edges)
  const {
    data: fullGraphData,
    isLoading: graphLoading,
    error: graphError,
    refetch: refetchGraph,
  } = useQuery<GraphData>({
    queryKey: ['full-graph', projectId],
    queryFn: () => graphApi.getFullGraph(projectId!),
    enabled: !!projectId,
  })

  // Filter and transform data
  useEffect(() => {
    if (!fullGraphData) return

    // Filter nodes by selected types and search query
    // V2: Use getDisplayType to prefer definition_type over node_type
    let filteredNodes = fullGraphData.nodes.filter((node) =>
      selectedNodeTypes.includes(getDisplayType(node))
    )

    // Apply search filter
    if (searchQuery) {
      const query = searchQuery.toLowerCase()
      filteredNodes = filteredNodes.filter(
        (node) =>
          node.name.toLowerCase().includes(query) ||
          node.qualified_name.toLowerCase().includes(query)
      )
    }

    // Filter edges to only include visible nodes
    const nodeIds = new Set(filteredNodes.map((n) => n.qualified_name))
    const filteredEdges = fullGraphData.edges.filter(
      (e) => nodeIds.has(e.source) && nodeIds.has(e.target)
    )

    const forceData = toForceGraphData({
      nodes: filteredNodes,
      edges: filteredEdges,
    })

    setGraphData(forceData)
  }, [fullGraphData, selectedNodeTypes, searchQuery])

  // Handle graph ready - store ref to graph methods
  const handleGraphReady = useCallback((methods: unknown) => {
    graphRefMethods.current = methods
  }, [])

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
    if (graphRefMethods.current) {
      const currentZoom = graphRefMethods.current.zoom()
      graphRefMethods.current.zoom(currentZoom * 1.5, 300)
    }
  }, [])

  const handleZoomOut = useCallback(() => {
    if (graphRefMethods.current) {
      const currentZoom = graphRefMethods.current.zoom()
      graphRefMethods.current.zoom(currentZoom / 1.5, 300)
    }
  }, [])

  const handleFitView = useCallback(() => {
    if (graphRefMethods.current) {
      graphRefMethods.current.zoomToFit(400, 50)
    }
  }, [])

  const handleReset = useCallback(() => {
    setSelectedNode(null)
    setNodeEdges([])
    setSearchQuery('')
    setSelectedNodeTypes(allNodeTypes)
    refetchGraph()
  }, [refetchGraph, allNodeTypes])

  // Loading state
  if (graphLoading || statsLoading) {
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
  if (graphError || statsError) {
    return (
      <Layout>
        <div className="h-[calc(100vh-64px)] flex items-center justify-center">
          <div className="text-center">
            <AlertCircle className="h-12 w-12 text-red-500 mx-auto mb-4" />
            <h3 className="text-lg font-medium text-gray-900 mb-2">
              Failed to load graph
            </h3>
            <p className="text-gray-600 mb-4">
              {graphError instanceof Error
                ? graphError.message
                : 'An error occurred while loading the graph'}
            </p>
            <div className="flex gap-2 justify-center">
              <Link to={`/projects/${projectId}`}>
                <Button variant="outline">
                  <ArrowLeft className="h-4 w-4 mr-2" />
                  Back to Project
                </Button>
              </Link>
              <Button onClick={() => refetchGraph()}>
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
          allNodeTypes={allNodeTypes}
        />

        {/* Main content */}
        <div className="flex-1 flex overflow-hidden">
          {/* Graph area */}
          <div className="flex-1 relative">
            <GraphViewer
              data={graphData}
              onNodeClick={handleNodeClick}
              selectedNodeId={selectedNode?.id}
              onGraphReady={handleGraphReady}
            />

            {/* Legend overlay */}
            <div className="absolute bottom-4 left-4">
              <GraphLegend nodeTypes={allNodeTypes} />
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
