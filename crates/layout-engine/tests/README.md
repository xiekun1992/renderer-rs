# CSS 功能测试用例

本目录包含按 CSS 功能特性分类的测试用例，用于验证 layout-engine 的布局计算是否与浏览器一致。

## 目录结构

```
tests/
├── layout/           # 基础布局 (Block, Inline, 组合布局)
├── flexbox/          # Flexbox 布局
├── grid/             # Grid 网格布局
├── positioning/      # 定位系统 (static, relative, absolute, fixed, sticky)
├── box-model/        # 盒模型 (sizing, margin, padding)
├── float/            # 浮动布局
├── table/            # 表格布局
├── columns/          # 多列布局
├── text/             # 文本排版 (字体、行高、对齐)
└── visual/           # 视觉效果 (边框、阴影、变换等)
```

## 运行测试

### 运行所有测试
```bash
cargo test -p layout-engine --test layout_comparison_test test_all_html_files
```

### 按功能类别运行测试

#### 基础布局
```bash
cargo test -p layout-engine --test layout_comparison_test test_layout_category
```

#### Flexbox 布局
```bash
cargo test -p layout-engine --test layout_comparison_test test_flexbox_category
```

#### Grid 布局
```bash
cargo test -p layout-engine --test layout_comparison_test test_grid_category
```

#### 定位系统
```bash
cargo test -p layout-engine --test layout_comparison_test test_positioning_category
```

#### 盒模型
```bash
cargo test -p layout-engine --test layout_comparison_test test_box_model_category
```

#### 浮动布局
```bash
cargo test -p layout-engine --test layout_comparison_test test_float_category
```

#### 表格布局
```bash
cargo test -p layout-engine --test layout_comparison_test test_table_category
```

#### 多列布局
```bash
cargo test -p layout-engine --test layout_comparison_test test_columns_category
```

#### 文本排版
```bash
cargo test -p layout-engine --test layout_comparison_test test_text_category
```

#### 视觉效果
```bash
cargo test -p layout-engine --test layout_comparison_test test_visual_category
```

## 测试说明

每个测试用例都是一个 HTML 文件，包含特定的 CSS 功能。测试框架会：

1. 使用 layout-engine 计算布局
2. 使用 ChromeDriver 获取浏览器的实际布局
3. 对比两者的差异（容差: 70px）

### 测试结果

- **PASS**: 布局差异在容差范围内
- **FAIL**: 布局差异超过容差范围

### 缓存机制

测试结果会缓存在 `.browser_cache.json` 中，避免重复调用浏览器。当 HTML 文件内容变更时会自动失效。

## 添加新测试用例

1. 在对应的类别目录下创建 `test_*.html` 文件
2. 编写包含特定 CSS 功能的 HTML/CSS 代码
3. 运行对应类别的测试验证

## 当前实现状态

| 类别 | 测试数量 | 完成率 |
|------|---------|--------|
| layout | 6 | 100% |
| flexbox | 7 | 95% |
| grid | 1 | 90% |
| positioning | 4 | 75% |
| box-model | 3 | 100% |
| float | 1 | 100% |
| table | 1 | 85% |
| columns | 1 | 90% |
| text | 7 | 85% |
| visual | 14 | 80% |

详细的功能实现状态请参见项目根目录的 [features.md](../../features.md)