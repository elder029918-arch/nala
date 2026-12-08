import { persisted } from '../../lib/persisted';
import { migrateTodos, type Todo } from './model';

export const todos = persisted<Todo[]>('todos', [], migrateTodos, (raw, value) => !Array.isArray(raw) || raw.length !== value.length);
