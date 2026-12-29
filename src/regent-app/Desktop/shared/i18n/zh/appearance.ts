export const appearance = {
  title: '外观',
  description: 'Regent 在这台设备上的样子。',
  language: { label: '语言', hint: 'App 界面的语言。Regent 本人会用你的语言回答。', system: '跟随电脑' },
  themeLabel: '主题',
  themes: { light: '浅色', dark: '深色', system: '跟随电脑' },
  call: {
    label: '和 Butler 通话时',
    hint: '你们聊天时你看到的画面。',
    options: { face: (name: string) => `点阵 ${name}`, voice: '声音' },
  },
  who: {
    label: 'Butler 的角色',
    hint: 'Regent 是男性的面孔和声音，Ruth 是女性的。',
    options: { him: 'Regent', her: 'Ruth' },
  },
  glass: { label: '磨砂玻璃', hint: '桌面会柔和地透过侧边面板。' },
  picture: {
    label: 'Regent 的头像',
    hint: '显示在左上角名字旁边。',
    options: { glasses: '眼镜', icon: 'App 图标' },
  },
  foldOnCalls: {
    label: '通话时隐藏左侧面板',
    hint: '整个窗口都给 Butler。点左上角的按钮可以找回面板。',
  },
  newChats: {
    label: (name: string) => `新对话里的点阵 ${name}`,
    hint: '从页面下沿探出头来。',
  },
  dots: {
    label: '圆点',
    hint: '活泼的圆点会跟着指针走，Regent 工作时会泛起波纹。关闭后点阵 Regent 也会隐藏。',
    options: { lively: '活泼', still: '静止', off: '关闭' },
  },
} as const;
