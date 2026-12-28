const num = (n: number) => n.toLocaleString('zh');
const size = (bytes: number) =>
  bytes < 1024 ? `${bytes} 字节` : bytes < 1024 * 1024 ? `${Math.round(bytes / 1024)} KB` : `${(bytes / 1024 / 1024).toFixed(1)} MB`;

export const library = {
  words: {
    count: (pages: number, links: number, sources: number) =>
      `${num(pages)} 个页面，${num(links)} 个链接，来自 ${num(sources)} 个来源`,
    empty: '资料库是空的',
    emptyHint: '添加一个文件或网页。Regent 会写出互相链接的页面，并注明每一行的来源。',
    error: '无法加载资料库',
    canvasLabel: (pages: number) =>
      `${num(pages)} 个页面的图。方向键移动，加号和减号缩放，按 0 显示全部。用搜索打开某个页面。`,
    search: { label: '搜索资料库', none: '没有匹配的页面' },
    panel: { label: '页面详情', noLinks: '还没有链接到其他页面' },
  },
  openFolder: '打开文件夹',
  yours: '你写的',
  add: {
    open: '添加文件或链接',
    title: '添加到资料库',
    label: '文件路径或网址',
    placeholder: '粘贴路径或网址',
    next: '继续',
    choose: '选择文件…',
    fileTypes: '文档',
    drop: '也可以把文件拖到这个页面。',
    dropping: '松开即可添加到资料库',
    one: '请一个一个来：这个加好后再拖下一个。',
    checking: (name: string) => `正在这台电脑上读取 ${name}…`,
    price: (name: string, bytes: number) => `${name}，${size(bytes)}`,
    cost: (model: string, reads: number, writes: number) =>
      `${model} 大约读取 ${num(reads)} 个 token，最多写入 ${num(writes)} 个。目前还没有向它发送任何内容。`,
    yes: '添加',
    cancel: '取消',
    adding: (name: string) => `正在写关于 ${name} 的页面。可能需要几分钟。`,
    already: (name: string) => `${name} 已经在资料库里。`,
    added: (name: string, pages: number) => `已添加 ${name}：${num(pages)} 个页面。`,
  },
  check: {
    open: '检查',
    title: '页面检查',
    checking: '正在查看页面…',
    none: '没有失效的链接、丢失的来源，也没有无人链接的页面。',
    found: (n: number) => `${num(n)} 处需要看一下`,
    deep: '查找矛盾',
    yes: '比较页面',
    comparing: '正在比较页面。可能需要几分钟。请留在这里看结果。',
    noConflicts: '模型没有发现矛盾。',
  },
} as const;
