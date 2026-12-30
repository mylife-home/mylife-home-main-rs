import 'codemirror/lib/codemirror.css';
import 'codemirror/mode/javascript/javascript.js';

import { FunctionComponent } from 'react';
import { EditorConfiguration } from 'codemirror';

import CodeMirror from '../../common/code-mirror';

const options: EditorConfiguration = {
  mode: 'javascript',
  theme: 'default',
  lineNumbers: true,
}

const CodeEditor: FunctionComponent<{ value: string; onChange: (newValue: string) => void; }> = ({ value, onChange }) => {
  return (
    <CodeMirror
      editorDidMount={editor => { editor.setSize('100%', '100%'); }}
      options={options}
      value={value}
      onBeforeChange={(editor, data, value) => onChange(value)}
    />
  );
};

export default CodeEditor;
