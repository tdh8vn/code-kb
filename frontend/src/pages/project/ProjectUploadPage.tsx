import { useState } from 'react'
import { useParams, useNavigate, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { FileUploader, GitCloneForm } from '@/components/upload'
import { useProject } from '@/hooks/useProjects'
import { Button, Skeleton } from '@/components/ui'
import { ArrowLeft, Upload, GitBranch, AlertCircle, CheckCircle } from 'lucide-react'
import { cn } from '@/lib/utils'

type UploadMethod = 'file' | 'git'

export function ProjectUploadPage() {
  const { id } = useParams<{ id: string }>()
  const navigate = useNavigate()
  const { data, isLoading, error, refetch } = useProject(id!)
  const [uploadMethod, setUploadMethod] = useState<UploadMethod>('file')
  const [uploadComplete, setUploadComplete] = useState(false)

  const handleUploadSuccess = async () => {
    setUploadComplete(true)
    await refetch()
  }

  if (isLoading) {
    return (
      <Layout>
        <div className="max-w-2xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-64 w-full" />
        </div>
      </Layout>
    )
  }

  if (error || !data?.project) {
    return (
      <Layout>
        <div className="max-w-2xl mx-auto">
          <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
            <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-red-800">Failed to load project</h3>
            <p className="mt-1 text-sm text-red-600">
              {error instanceof Error ? error.message : 'Project not found'}
            </p>
          </div>
        </div>
      </Layout>
    )
  }

  const { project } = data

  return (
    <Layout>
      <div className="max-w-2xl mx-auto">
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
          <h1 className="text-2xl font-bold text-gray-900">Upload Source Code</h1>
          <p className="mt-1 text-gray-500">
            Upload your codebase for <strong>{project.name}</strong>
          </p>
        </div>

        {/* Upload Complete */}
        {uploadComplete && (
          <div className="bg-green-50 border border-green-200 rounded-lg p-6 mb-6">
            <div className="flex items-center gap-3">
              <CheckCircle className="h-8 w-8 text-green-600" />
              <div>
                <h3 className="font-medium text-green-800">Source Code Uploaded!</h3>
                <p className="text-sm text-green-700 mt-1">
                  Your source code has been uploaded successfully. You can now start indexing.
                </p>
              </div>
            </div>
            <div className="mt-4 flex gap-3">
              <Button onClick={() => navigate(`/projects/${id}/indexing`)}>
                Continue to Indexing
              </Button>
              <Button variant="outline" onClick={() => setUploadComplete(false)}>
                Upload More
              </Button>
            </div>
          </div>
        )}

        {/* Upload Methods */}
        {!uploadComplete && (
          <div className="bg-white rounded-lg border border-gray-200">
            {/* Method Tabs */}
            <div className="flex border-b border-gray-200">
              <button
                onClick={() => setUploadMethod('file')}
                className={cn(
                  'flex-1 flex items-center justify-center gap-2 px-4 py-3 text-sm font-medium transition-colors',
                  uploadMethod === 'file'
                    ? 'text-blue-600 border-b-2 border-blue-600 bg-blue-50'
                    : 'text-gray-600 hover:text-gray-900 hover:bg-gray-50'
                )}
              >
                <Upload className="h-4 w-4" />
                Upload Archive
              </button>
              <button
                onClick={() => setUploadMethod('git')}
                className={cn(
                  'flex-1 flex items-center justify-center gap-2 px-4 py-3 text-sm font-medium transition-colors',
                  uploadMethod === 'git'
                    ? 'text-blue-600 border-b-2 border-blue-600 bg-blue-50'
                    : 'text-gray-600 hover:text-gray-900 hover:bg-gray-50'
                )}
              >
                <GitBranch className="h-4 w-4" />
                Clone from Git
              </button>
            </div>

            {/* Upload Content */}
            <div className="p-6">
              {uploadMethod === 'file' ? (
                <FileUploader projectId={id!} onSuccess={handleUploadSuccess} />
              ) : (
                <GitCloneForm projectId={id!} onSuccess={handleUploadSuccess} />
              )}
            </div>
          </div>
        )}

        {/* Help text */}
        <div className="mt-6 bg-gray-50 rounded-lg p-4">
          <h4 className="text-sm font-medium text-gray-700 mb-2">Supported Formats</h4>
          <ul className="text-sm text-gray-600 space-y-1">
            <li>• <strong>Archive Upload:</strong> ZIP, tar.gz files up to 1GB</li>
            <li>• <strong>Git Clone:</strong> Public or private repositories (GitHub, GitLab, Bitbucket)</li>
          </ul>
          <h4 className="text-sm font-medium text-gray-700 mt-4 mb-2">Supported Languages</h4>
          <p className="text-sm text-gray-600">
            Python, JavaScript, TypeScript, Java, C++, C, Go, Rust, and more
          </p>
        </div>
      </div>
    </Layout>
  )
}
