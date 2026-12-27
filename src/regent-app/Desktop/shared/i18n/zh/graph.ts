import { library } from './library';

const num = (n: number) => n.toLocaleString('zh');

export const graph = {
  graph: {
    title: '知识图谱',
    open: '打开知识图谱',
    close: '关闭知识图谱',
    views: { label: '显示内容', memory: '记忆', timeline: '时间线', library: '资料库' },
    timeline: {
      label: 'Regent 每天学到的内容',
      count: (things: number) => `学到 ${num(things)} 件事`,
      today: '今天',
      yesterday: '昨天',
    },
    memory: {
      count: (memories: number, links: number) => `${num(memories)} 条记忆，${num(links)} 个链接`,
      empty: '还没有记忆',
      emptyHint: '告诉 Regent 一件值得记住的事。它会出现在这里，并和相关内容连在一起。',
      error: '无法加载知识图谱',
      canvasLabel: (memories: number) =>
        `${num(memories)} 条记忆的图。方向键移动，加号和减号缩放，按 0 显示全部。用搜索打开某条记忆。`,
      search: { label: '搜索记忆', none: '没有匹配的记忆' },
      panel: { label: '记忆详情', noLinks: '还没有链接到其他内容' },
    },
    library,
    emptyAction: '开始对话',
    retry: '重试',
    zoomIn: '放大',
    zoomOut: '缩小',
    fit: '显示全部',
    kindsLabel: '记忆类型',
    you: '你',
    onlyKind: (kind: string) => `只显示：${kind}`,
    kinds: {
      memory: '记忆',
      user: '关于你',
      episode: '对话',
      entity: '人或事物',
      fact: '事实',
      goal: '目标',
      preference: '偏好',
      habit: '习惯',
      constraint: '限制',
      page: '页面',
      skill: '技能',
    } as Record<string, string>,
    search: {
      results: '搜索结果',
      found: (n: number, shown: number) =>
        n > shown ? `共 ${num(n)} 个匹配，显示前 ${shown} 个` : `${num(n)} 个匹配`,
    },
    panel: {
      close: '关闭',
      noContent: '没有详情',
      changeAbout: '在智能体页面修改',
      relations: {
        similar_to: '相似的记忆',
        from_session: '来自同一次对话',
        see_also: '链接的页面',
        about_you: '关于你',
      } as Record<string, string>,
    },
  },
} as const;
