export const appearance = {
  title: '外觀',
  description: 'Regent 在這台裝置上的樣子。',
  language: { label: '語言', hint: 'App 介面的語言。Regent 本人會用你的語言回答。', system: '跟電腦一樣' },
  themeLabel: '主題',
  themes: { light: '淺色', dark: '深色', system: '跟電腦一樣' },
  call: {
    label: '和 Butler 通話時',
    hint: '你們聊天時你看到的畫面。',
    options: { face: (name: string) => `點陣 ${name}`, voice: '聲音' },
  },
  who: {
    label: 'Butler 的角色',
    hint: 'Regent 是男性的面孔和聲音，Ruth 是女性的。',
    options: { him: 'Regent', her: 'Ruth' },
  },
  glass: { label: '霧面玻璃', hint: '桌面會柔和地透過側邊面板。' },
  picture: {
    label: 'Regent 的圖片',
    hint: '顯示在左上角名字旁邊。',
    options: { glasses: '眼鏡', icon: 'App 圖示' },
  },
  foldOnCalls: {
    label: '通話時隱藏左側面板',
    hint: '整個視窗都給 Butler。按左上角的按鈕可以叫回面板。',
  },
  newChats: {
    label: (name: string) => `新對話裡的點陣 ${name}`,
    hint: '從頁面下緣探出頭來。',
  },
  dots: {
    label: '圓點',
    hint: '活潑的圓點會跟著游標走，Regent 工作時會泛起漣漪。關閉後點陣 Regent 也會隱藏。',
    options: { lively: '活潑', still: '靜止', off: '關閉' },
  },
} as const;
