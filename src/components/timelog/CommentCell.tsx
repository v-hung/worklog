import { TIMELOG_MESSAGES } from '@/constants/timelog';

export interface CommentCellProps {
  comments: string[];
}

export function CommentCell({ comments }: CommentCellProps) {
  if (comments.length === 0) {
    return (
      <span
        className="text-muted-foreground"
        aria-label={TIMELOG_MESSAGES.noCommentLabel}
      >
        —
      </span>
    );
  }

  return (
    <div className="flex flex-col gap-0.5 whitespace-pre-wrap break-words">
      {comments.map((comment, index) => (
        <div key={`${index}-${comment}`} className="leading-snug">
          {comment}
        </div>
      ))}
    </div>
  );
}
