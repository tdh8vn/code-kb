import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject } from '@/hooks/useProjects'
import { SummaryEmbeddingPanel, CodeEmbeddingPanel } from '@/components/enrichment'
import { Skeleton } from '@/components/ui'
import { ArrowLeft, AlertCircle, Database, Lock, Code2 } from 'lucide-react'

export function EmbeddingPage() {
  const { id } = useParams<{ id: string }>()
  const { data: projectData, isLoading, error } = useProject(id!)

  if (isLoading) {
    return (
      <Layout>
        <div className="max-w-4xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-32 w-full" />
          <Skeleton className="h-64 w-full" />
        </div>
      </Layout>
    )
  }

  if (error || !projectData?.project) {
    return (
      <Layout>
        <div className="max-w-4xl mx-auto">
          <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
            <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-red-800">Project not found</h3>
          </div>
        </div>
      </Layout>
    )
  }

  const { project } = projectData
  const isEnriched = project.status === 'enriched'

  // Must be enriched to access embedding
  if (!isEnriched) {
    return (
      <Layout>
        <div className="max-w-4xl mx-auto">
          <Link
            to={`/projects/${id}`}
            className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
          >
            <ArrowLeft className="h-4 w-4 mr-1" />
            Back to Project
          </Link>

          <div className="bg-yellow-50 border border-yellow-200 rounded-lg p-6 text-center">
            <Lock className="h-10 w-10 text-yellow-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-yellow-800">Project must be enriched first</h3>
            <p className="mt-2 text-sm text-yellow-700">
              Complete the enrichment process before generating embeddings.
            </p>
            <Link
              to={`/projects/${id}/enrichment-plan`}
              className="mt-4 inline-flex items-center px-4 py-2 border border-transparent text-sm font-medium rounded-md text-white bg-purple-600 hover:bg-purple-700"
            >
              Go to Enrichment
            </Link>
          </div>
        </div>
      </Layout>
    )
  }

  return (
    <Layout>
      <div className="max-w-4xl mx-auto">
        {/* Back button */}
        <Link
          to={`/projects/${id}`}
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Project
        </Link>

        {/* Header */}
        <div className="mb-6">
          <h1 className="text-2xl font-bold text-gray-900 flex items-center gap-2">
            <Database className="h-6 w-6 text-cyan-600" />
            Vector Embeddings
          </h1>
          <p className="mt-1 text-gray-500">
            Generate vector embeddings for semantic code search in <strong>{project.name}</strong>
          </p>
        </div>

        {/* Summary Embedding Section */}
        <section className="mb-8">
          <div className="flex items-center gap-2 mb-4">
            <Database className="h-5 w-5 text-purple-600" />
            <h2 className="text-lg font-semibold text-gray-900">Summary Embedding</h2>
          </div>

          {/* Summary Info */}
          <div className="bg-purple-50 border border-purple-200 rounded-lg p-4 mb-4">
            <div className="grid grid-cols-2 gap-4 text-sm text-purple-800">
              <div>
                <h4 className="font-medium mb-1">Model</h4>
                <p className="text-purple-700">voyage-3.5 (1024 dimensions)</p>
              </div>
              <div>
                <h4 className="font-medium mb-1">Pricing</h4>
                <p className="text-purple-700">$0.06/M tokens (200M free tier)</p>
              </div>
              <div>
                <h4 className="font-medium mb-1">What gets embedded</h4>
                <ul className="text-purple-700 text-xs space-y-0.5">
                  <li>• SummaryChunk nodes (overview, logic_steps, etc.)</li>
                  <li>• Parent nodes (Function, Class, Module, DynamicNode)</li>
                </ul>
              </div>
              <div>
                <h4 className="font-medium mb-1">Purpose</h4>
                <p className="text-purple-700">Semantic search over enriched code summaries.</p>
              </div>
            </div>
          </div>

          {/* Summary Embedding Panel */}
          <SummaryEmbeddingPanel
            projectId={id!}
            projectStatus={project.status}
          />
        </section>

        {/* Code Embedding Section */}
        <section className="mb-8">
          <div className="flex items-center gap-2 mb-4">
            <Code2 className="h-5 w-5 text-blue-600" />
            <h2 className="text-lg font-semibold text-gray-900">Code Embedding</h2>
          </div>

          {/* Code Info */}
          <div className="bg-blue-50 border border-blue-200 rounded-lg p-4 mb-4">
            <div className="grid grid-cols-2 gap-4 text-sm text-blue-800">
              <div>
                <h4 className="font-medium mb-1">Model</h4>
                <p className="text-blue-700">voyage-code-3 (1024 dimensions)</p>
              </div>
              <div>
                <h4 className="font-medium mb-1">Pricing</h4>
                <p className="text-blue-700">$0.18/M tokens (code-optimized)</p>
              </div>
              <div>
                <h4 className="font-medium mb-1">What gets embedded</h4>
                <ul className="text-blue-700 text-xs space-y-0.5">
                  <li>• Function/Method source code</li>
                  <li>• AST-aware chunks (respects syntax)</li>
                </ul>
              </div>
              <div>
                <h4 className="font-medium mb-1">Purpose</h4>
                <p className="text-blue-700">Semantic search over actual code implementation.</p>
              </div>
            </div>
          </div>

          {/* Code Embedding Panel */}
          <CodeEmbeddingPanel
            projectId={id!}
            projectStatus={project.status}
          />
        </section>

        {/* Help section */}
        <div className="bg-gray-50 rounded-lg p-4">
          <h4 className="text-sm font-medium text-gray-700 mb-2">How Embedding Works</h4>
          <div className="text-sm text-gray-600 space-y-2">
            <p>
              <strong>Summary Embedding:</strong> Each enriched entity's summary is split into chunks
              (overview, logic_steps, etc.) and embedded. Great for natural language queries about functionality.
            </p>
            <p>
              <strong>Code Embedding:</strong> Actual source code is chunked using AST-aware splitting
              that respects syntax boundaries. Optimized for code-to-code similarity search.
            </p>
            <p>
              <strong>Search Flow:</strong> Your query is embedded and compared against both types
              for comprehensive results - matching by description (summary) or by code patterns (code).
            </p>
          </div>
        </div>
      </div>
    </Layout>
  )
}
