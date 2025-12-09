import { useParams, Link, useNavigate } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject, useIndexPlan, useStartIndexing } from '@/hooks/useProjects'
import { IndexPlanViewer } from '@/components/indexing'
import { Skeleton } from '@/components/ui'
import { ArrowLeft, AlertCircle, FileSearch, Play } from 'lucide-react'

export function IndexPlanPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { data: projectData, isLoading: projectLoading } = useProject(id!)
  const { data: indexPlan, isLoading: planLoading, error: planError } = useIndexPlan(
    id!,
    projectData?.project?.status === 'uploaded'
  )
  const startIndexing = useStartIndexing()

  const handleStartIndexing = async () => {
    try {
      await startIndexing.mutateAsync({ id: id! })
      // Navigate to indexing progress page after starting
      navigate(`/projects/${id}/indexing`)
    } catch (error) {
      console.error('Failed to start indexing:', error)
    }
  }

  if (projectLoading || planLoading) {
    return (
      <Layout>
        <div className="max-w-4xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-32 w-full" />
          <Skeleton className="h-96 w-full" />
        </div>
      </Layout>
    )
  }

  if (!projectData?.project) {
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

  // Show error if project hasn't been uploaded yet
  if (project.status !== 'uploaded' && project.status !== 'indexed' && project.status !== 'indexing') {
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
            <FileSearch className="h-10 w-10 text-yellow-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-yellow-800">Source code not uploaded</h3>
            <p className="mt-2 text-sm text-yellow-700">
              Upload source code first to view the index plan.
            </p>
            <Link
              to={`/projects/${id}/upload`}
              className="mt-4 inline-flex items-center px-4 py-2 border border-transparent text-sm font-medium rounded-md text-white bg-blue-600 hover:bg-blue-700"
            >
              Upload Source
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
            <FileSearch className="h-6 w-6" />
            Index Plan
          </h1>
          <p className="mt-1 text-gray-500">
            Preview which files will be indexed for <strong>{project.name}</strong>
          </p>
        </div>

        {/* Error state */}
        {planError && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
            <div className="flex items-start gap-2">
              <AlertCircle className="h-5 w-5 text-red-500 flex-shrink-0 mt-0.5" />
              <div>
                <h4 className="font-medium text-red-800">Failed to load index plan</h4>
                <p className="text-sm text-red-700 mt-1">
                  {planError instanceof Error ? planError.message : 'An error occurred'}
                </p>
              </div>
            </div>
          </div>
        )}

        {/* Index plan viewer */}
        {indexPlan && (
          <IndexPlanViewer
            plan={indexPlan}
            onStartIndexing={project.status === 'uploaded' ? handleStartIndexing : undefined}
            isStartingIndex={startIndexing.isPending}
          />
        )}

        {/* Help section */}
        <div className="mt-6 bg-gray-50 rounded-lg p-4">
          <h4 className="text-sm font-medium text-gray-700 mb-2">Understanding the Index Plan</h4>
          <ul className="text-sm text-gray-600 space-y-1">
            <li>
              <strong>Indexable files</strong> - Source code files that will be parsed (e.g., .py, .js, .java)
            </li>
            <li>
              <strong>Non-indexable files</strong> - Files that won't be parsed (e.g., images, binaries, configs)
            </li>
            <li>
              <strong>Language badges</strong> - Show the detected programming language
            </li>
            <li>
              <strong>File size</strong> - Size of each file in the project
            </li>
          </ul>
        </div>

        {/* Actions for projects that are already indexed */}
        {(project.status === 'indexed' || project.status === 'indexing') && (
          <div className="mt-6 flex items-center justify-between p-4 bg-blue-50 border border-blue-200 rounded-lg">
            <div>
              <h4 className="font-medium text-blue-900">
                {project.status === 'indexed' ? 'Project is indexed' : 'Indexing in progress'}
              </h4>
              <p className="text-sm text-blue-700 mt-1">
                {project.status === 'indexed'
                  ? 'You can start a new indexing job to re-process all files.'
                  : 'Go to the indexing page to view progress.'}
              </p>
            </div>
            <Link
              to={`/projects/${id}/indexing`}
              className="inline-flex items-center px-4 py-2 border border-transparent text-sm font-medium rounded-md text-white bg-blue-600 hover:bg-blue-700"
            >
              {project.status === 'indexed' ? (
                <>
                  <Play className="h-4 w-4 mr-2" />
                  Re-index
                </>
              ) : (
                'View Progress'
              )}
            </Link>
          </div>
        )}
      </div>
    </Layout>
  )
}
