import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';

import { AppState } from '../../../store/types';
import { getGitDiffChunk } from '../../../store/git/selectors';
import { GitDiffChange } from '../../../store/git/types';

// https://github.com/olahol/viewdiff/blob/master/client.js

const Table = styled('table')({
  fontFamily: `Consolas, 'Liberation Mono', Menlo, Courier, monospace;`,
  borderCollapse: 'collapse',
  width: '100%',

  '& td': {
    padding: '5px 10px',
    fontSize: '12px',
  },

  '& .line-number': {
    width: '1%',
    whiteSpace: 'nowrap',
  },

  '& .chunk': {
    backgroundColor: '#f4f7fb',
    color: '#bbb',

    '& .line-number': {
      padding: '15px 10px',
    },
  },

  '& .add': {
    backgroundColor: '#dbffdb',
    fontWeight: 600,
  },

  '& .del': {
    backgroundColor: '#ffdddd',
    fontWeight: 600,
  },
});

const DiffView: FunctionComponent<{ chunks: string[]; }> = ({ chunks }) => (
  <Table>
    {chunks.map(chunkId => (
      <ChunkView key={chunkId} chunkId={chunkId} />
    ))}
  </Table>
);

export default DiffView;

const ChunkView: FunctionComponent<{ chunkId: string }> = ({ chunkId }) => {
  const chunk = useSelector((store: AppState) => getGitDiffChunk(store, chunkId));

  return (
    <tbody>
      <tr className="chunk">
        <td className="line-number">---</td>
        <td className="line-number">+++</td>
        <td>{chunk.content}</td>
      </tr>
      {chunk.changes.map((change, index) => (
        <Change key={index} change={change} />
      ))}
    </tbody>
  );
};

const Change: FunctionComponent<{ change: GitDiffChange }> = ({ change }) => {
  const ln1 = change.type === 'normal' ? change.ln1 : change.ln;
  const ln2 = change.type === 'normal' ? change.ln2 : change.ln;

  return (
    <tr className={change.type}>
      <td className="line-number">
        {change.type !== 'add' && ln1}
      </td>
      <td className="line-number">
        {change.type !== 'del' && ln2}
      </td>
      <td>
        {change.content}
      </td>
    </tr>
  );
}
