import { useCallback, useMemo } from 'react'
import {
    ReactFlow,
    Controls,
    Background,
    useNodesState,
    useEdgesState,
    addEdge,
    Connection,
    Edge,
    Node,
    Position,
} from '@xyflow/react'
import '@xyflow/react/dist/style.css'
import dagre from 'dagre'
import { OrgHierarchyNode } from '@/api/types'
import { HierarchyNode } from './HierarchyNode'

const nodeWidth = 280
const nodeHeight = 160

const getLayoutedElements = (nodes: Node[], edges: Edge[]) => {
    const dagreGraph = new dagre.graphlib.Graph()
    dagreGraph.setDefaultEdgeLabel(() => ({}))

    dagreGraph.setGraph({ rankdir: 'TB', nodesep: 50, ranksep: 100 })

    nodes.forEach((node) => {
        dagreGraph.setNode(node.id, { width: nodeWidth, height: nodeHeight })
    })

    edges.forEach((edge) => {
        dagreGraph.setEdge(edge.source, edge.target)
    })

    dagre.layout(dagreGraph)

    const newNodes = nodes.map((node) => {
        const nodeWithPosition = dagreGraph.node(node.id)
        return {
            ...node,
            targetPosition: Position.Top,
            sourcePosition: Position.Bottom,
            position: {
                x: nodeWithPosition.x - nodeWidth / 2,
                y: nodeWithPosition.y - nodeHeight / 2,
            },
        }
    })

    return { nodes: newNodes, edges }
}

interface HierarchyGraphProps {
    data: OrgHierarchyNode[]
}

const nodeTypes = {
    orgNode: HierarchyNode,
} as any

export function HierarchyGraph({ data }: HierarchyGraphProps) {
    // Transform API data to React Flow nodes/edges
    const { nodes: layoutedNodes, edges: layoutedEdges } = useMemo(() => {
        const nodes: Node[] = []
        const edges: Edge[] = []

        data.forEach((org) => {
            nodes.push({
                id: org.id,
                type: 'orgNode',
                data: { ...org }, // Pass all org data to node
                position: { x: 0, y: 0 }, // Position set by dagre later
            })

            if (org.parent_id) {
                edges.push({
                    id: `e${org.parent_id}-${org.id}`,
                    source: org.parent_id,
                    target: org.id,
                    type: 'smoothstep',
                    animated: true,
                    style: { stroke: 'hsl(var(--primary))' },
                })
            }
        })

        return getLayoutedElements(nodes, edges)
    }, [data])

    const [nodes, setNodes, onNodesChange] = useNodesState(layoutedNodes)
    const [edges, setEdges, onEdgesChange] = useEdgesState(layoutedEdges)

    // Update nodes/edges when data changes (and layout is recomputed)
    useMemo(() => {
        setNodes(layoutedNodes)
        setEdges(layoutedEdges)
    }, [layoutedNodes, layoutedEdges, setNodes, setEdges])

    const onConnect = useCallback(
        (params: Connection) => setEdges((eds) => addEdge(params, eds)),
        [setEdges]
    )

    return (
        <div className="h-[calc(100vh-120px)] w-full border rounded-lg bg-background/50 backdrop-blur-sm">
            <ReactFlow
                nodes={nodes}
                edges={edges}
                onNodesChange={onNodesChange}
                onEdgesChange={onEdgesChange}
                onConnect={onConnect}
                nodeTypes={nodeTypes}
                fitView
                className="bg-muted/10"
            >
                <Controls />
                <Background gap={12} size={1} />
            </ReactFlow>
        </div>
    )
}
