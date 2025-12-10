// Standalone page for Dynamic Node Types
import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { DynamicNodeTypeEditor } from '@/components/dynamic-node-types'
import { ArrowLeft } from 'lucide-react'

export function DynamicNodeTypesPage() {
  const { id: projectId } = useParams<{ id: string }>()

  if (!projectId) {
    return (
      <Layout>
        <div className="text-center py-12 text-red-500">Project ID is required</div>
      </Layout>
    )
  }

  return (
    <Layout>
      <div className="max-w-4xl mx-auto">
        {/* Back link */}
        <Link
          to={`/projects/${projectId}`}
          className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-4"
        >
          <ArrowLeft className="h-4 w-4 mr-1" />
          Back to Project
        </Link>

        {/* Header */}
        <div className="mb-6">
          <h1 className="text-2xl font-bold text-gray-900">Dynamic Node Types</h1>
          <p className="text-gray-600 mt-1">
            Define custom node types for non-indexed files like configs, docs, and SQL files
          </p>
        </div>

        {/* Editor */}
        <div className="bg-white border border-gray-200 rounded-lg p-6">
          <DynamicNodeTypeEditor projectId={projectId} />
        </div>
      </div>
    </Layout>
  )
}

export default DynamicNodeTypesPage
