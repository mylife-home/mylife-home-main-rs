import 'codemirror/lib/codemirror.css';
import 'codemirror/mode/javascript/javascript.js';

import { FunctionComponent } from 'react';
import { EditorConfiguration } from 'codemirror';

import CodeMirror from '../common/code-mirror';

const options: EditorConfiguration = {
  mode: { name: 'javascript', json: true },
  theme: 'default',
  lineNumbers: true,
};

const JssEditor: FunctionComponent<{ value: string; onChange?: (newValue: string) => void; }> = ({ value, onChange }) => {
  const finalOptions = { ...options, readonly: !onChange};

  return (
    <CodeMirror
      editorDidMount={editor => { editor.setSize('100%', '100%'); }}
      options={finalOptions}
      value={value}
      onBeforeChange={onChange && ((editor, data, value) => onChange(value))}
    />
  );
};

export default JssEditor;
