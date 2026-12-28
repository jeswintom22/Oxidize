import { useLayoutEffect, useRef, useState } from "react";
import { ArrowUpRight, Check, Pin } from "lucide-react";
import { topics } from "./topics";
import "./topic-roadmap.css";

const groups = [...new Set(topics.map(topic => topic.group))];
const descriptions: Record<string, string> = {
  "First steps": "Get comfortable with Rust’s syntax and types by translating small Python programs.",
  "Control flow": "Trace comparisons, loops, and recursive calls in both languages.",
  Ownership: "See when Rust moves a value, borrows it, or lets you change it in place.",
  Collections: "Compare Rust’s approach to strings, lists, maps, and iterators with the Python you know.",
};

export function TopicRoadmap({ filter, completed, staticMotion }: {
  filter: string;
  completed: string[];
  staticMotion: boolean;
}) {
  const root = useRef<HTMLOListElement>(null);
  const [path, setPath] = useState("");
  const milestones = groups.map((group, index) => ({
    group,
    index,
    lessons: topics.filter(topic => topic.group === group &&
      `${topic.title} ${topic.group} ${topic.why}`.toLowerCase().includes(filter)),
  })).filter(milestone => milestone.lessons.length);
  const shownGroups = milestones.map(milestone => milestone.group).join("|");

  useLayoutEffect(() => {
    const list = root.current;
    if (!list) return;
    const pins = [...list.querySelectorAll(".roadmap-pin")];
    const measure = () => {
      const bounds = list.getBoundingClientRect();
      const anchors = pins.map(pin => {
        const rect = pin.getBoundingClientRect();
        return { x: rect.x + rect.width / 2 - bounds.x, y: rect.y + rect.height / 2 - bounds.y };
      });
      const start = anchors[0];
      setPath(start && anchors.length > 1 ? anchors.slice(1).reduce((path, point, index) => {
        const previous = anchors[index];
        const bend = previous.y + (point.y - previous.y) * 0.6;
        return `${path} C ${previous.x} ${bend}, ${point.x} ${bend}, ${point.x} ${point.y}`;
      }, `M ${start.x} ${start.y}`) : "");
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(list);
    for (const card of list.children) observer.observe(card);
    return () => observer.disconnect();
  }, [filter, shownGroups]);

  if (!milestones.length) return <p role="status">No topics found. Try a different search.</p>;

  return <section className="topic-roadmap" aria-label="Learn Rust roadmap" data-motion={staticMotion ? "static" : undefined}>
    <p className="roadmap-progress">{completed.length} of {topics.length} topics complete</p>
    <div className="roadmap-layout">
      {path && <svg className="roadmap-trail" aria-hidden="true"><path d={path} /></svg>}
      <ol className="roadmap-list" ref={root}>
        {milestones.map(({ group, index, lessons }) => <li key={group} className="roadmap-milestone" data-theme={index}>
          <section className="roadmap-board" aria-labelledby={`roadmap-group-${index}`}>
            <div className="roadmap-pin"><Pin aria-hidden="true" /></div>
            <div className="roadmap-note">
              <span className="roadmap-number" aria-hidden="true">{String(index + 1).padStart(2, "0")}</span>
              <h2 id={`roadmap-group-${index}`}>{group}</h2>
              <p>{descriptions[group]}</p>
              <ul className="roadmap-lessons">
                {lessons.map(topic => {
                  const done = completed.includes(topic.id);
                  return <li key={topic.id}>
                    <a href={`#/learn/${topic.id}`}>
                      <span>{topic.title}</span>
                      {done ? <span className="roadmap-complete"><Check aria-hidden="true" /> Complete</span>
                        : <ArrowUpRight aria-hidden="true" />}
                    </a>
                  </li>;
                })}
              </ul>
            </div>
          </section>
        </li>)}
      </ol>
    </div>
  </section>;
}
