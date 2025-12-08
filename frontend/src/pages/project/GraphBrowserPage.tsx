import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { Button } from '@/components/ui'
import { ArrowLeft, ExternalLink, Maximize2, AlertTriangle } from 'lucide-react'
import { useState, useEffect } from 'react'

// FalkorDB Browser URL - maps to docker port 3009
const FALKORDB_BROWSER_URL = 'http://localhost:3009'

export function GraphBrowserPage() {
  const { id: projectId } = useParams<{ id: string }>()
  const [isFullscreen, setIsFullscreen] = useState(false)
  const [iframeError, setIframeError] = useState(false)
  const [iframeLoaded, setIframeLoaded] = useState(false)

  // Graph name follows the pattern: project_{project_id}
  const graphName = `project_${projectId}`

  // Check if FalkorDB Browser is accessible
  useEffect(() => {
    const checkBrowser = async () => {
      try {
        // Try to fetch the browser URL
        await fetch(FALKORDB_BROWSER_URL, { mode: 'no-cors' })
        // If we get here, the server is at least responding
        setIframeError(false)
      } catch {
        setIframeError(true)
      }
    }
    checkBrowser()
  }, [])

  const handleFullscreen = () => {
    const iframe = document.getElementById('falkordb-browser') as HTMLIFrameElement
    if (iframe) {
      if (document.fullscreenElement) {
        document.exitFullscreen()
        setIsFullscreen(false)
      } else {
        iframe.requestFullscreen()
        setIsFullscreen(true)
      }
    }
  }

  return (
    <Layout>
      <div className="h-[calc(100vh-64px)] flex flex-col">
        {/* Header */}
        <div className="bg-white border-b border-gray-200 px-4 py-2 flex items-center justify-between">
          <div className="flex items-center gap-4">
            <Link
              to={`/projects/${projectId}/graph`}
              className="text-gray-500 hover:text-gray-700"
            >
              <ArrowLeft className="h-5 w-5" />
            </Link>
            <h1 className="text-lg font-semibold text-gray-900">FalkorDB Browser</h1>
            <span className="text-sm text-gray-500">
              Graph: <code className="bg-gray-100 px-2 py-0.5 rounded">{graphName}</code>
            </span>
          </div>
          <div className="flex items-center gap-2">
            <Button
              variant="outline"
              size="sm"
              onClick={handleFullscreen}
            >
              <Maximize2 className="h-4 w-4 mr-1" />
              {isFullscreen ? 'Exit Fullscreen' : 'Fullscreen'}
            </Button>
            <a
              href={FALKORDB_BROWSER_URL}
              target="_blank"
              rel="noopener noreferrer"
            >
              <Button variant="outline" size="sm">
                <ExternalLink className="h-4 w-4 mr-1" />
                Open in New Tab
              </Button>
            </a>
          </div>
        </div>

        {/* Query hint */}
        <div className="bg-blue-50 border-b border-blue-200 px-4 py-2">
          <p className="text-sm text-blue-800">
            <strong>Tip:</strong> To view this project's graph, select graph{' '}
            <code className="bg-blue-100 px-1 rounded">{graphName}</code> and run:{' '}
            <code className="bg-blue-100 px-1 rounded">MATCH (n) RETURN n LIMIT 100</code>
          </p>
        </div>

        {/* FalkorDB Browser iframe or fallback */}
        <div className="flex-1 bg-gray-100 relative">
          {iframeError ? (
            <div className="absolute inset-0 flex items-center justify-center">
              <div className="text-center max-w-md p-8">
                <AlertTriangle className="h-12 w-12 text-amber-500 mx-auto mb-4" />
                <h3 className="text-lg font-medium text-gray-900 mb-2">
                  FalkorDB Browser Not Available
                </h3>
                <p className="text-gray-600 mb-4">
                  The FalkorDB Browser service is not accessible. This could be because:
                </p>
                <ul className="text-left text-sm text-gray-600 mb-6 space-y-1">
                  <li>• Docker containers are not running</li>
                  <li>• FalkorDB browser is blocked by X-Frame-Options</li>
                  <li>• Network connectivity issues</li>
                </ul>
                <div className="flex flex-col gap-2">
                  <a
                    href={FALKORDB_BROWSER_URL}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="w-full"
                  >
                    <Button variant="primary" className="w-full">
                      <ExternalLink className="h-4 w-4 mr-2" />
                      Open FalkorDB Browser in New Tab
                    </Button>
                  </a>
                  <Link to={`/projects/${projectId}/graph`} className="w-full">
                    <Button variant="outline" className="w-full">
                      <ArrowLeft className="h-4 w-4 mr-2" />
                      Use Built-in Graph Viewer
                    </Button>
                  </Link>
                </div>
              </div>
            </div>
          ) : (
            <>
              {!iframeLoaded && (
                <div className="absolute inset-0 flex items-center justify-center bg-gray-100">
                  <div className="text-center">
                    <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600 mx-auto mb-2" />
                    <p className="text-gray-600">Loading FalkorDB Browser...</p>
                  </div>
                </div>
              )}
              <iframe
                id="falkordb-browser"
                src={FALKORDB_BROWSER_URL}
                className="w-full h-full border-0"
                title="FalkorDB Browser"
                allow="fullscreen"
                onLoad={() => setIframeLoaded(true)}
                onError={() => setIframeError(true)}
              />
            </>
          )}
        </div>
      </div>
    </Layout>
  )
}
